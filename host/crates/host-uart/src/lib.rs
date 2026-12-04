use std::io::{self, BufReader, Read};

use boot_core::{
    Command, CommandError, Event, FrameReader, MAX_FRAME, MessageError, SlotError, SlotHeader,
    Slots, decode_frame,
};
use serialport::{SerialPort, SerialPortType};
use std::time::{Duration, Instant};

use crate::Error::Rejected;

const BAUD_RATE: u32 = 115_200;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(50); // 50 ms, NOTE this is not boot-core Duration! 
const RESEND_INTERVAL: Duration = Duration::from_millis(500); // 500 ms, NOTE this is not boot-core Duration! 
const ERASE_TIMEOUT: Duration = Duration::from_secs(5); // 5 s, flash erasion can take quite long
/// ST-LINK USB vendor ID
const ST_VID: u16 = 0x0483;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("serial port: {0}")]
    Port(#[from] serialport::Error),

    #[error("serial I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("no answer from the bootloader within {0:?}")]
    Timeout(Duration),

    #[error("slot {0} does not exist")]
    NoSuchSlot(usize),

    #[error("bootloader is booting slot {0} instead (button pressed?)")]
    BootedOther(u8),

    #[error("bootloader rejected the command: {0:?}")]
    Rejected(CommandError),

    #[error("bootloader sent an event that host doesn't understand (tag 0x{tag:02x}): {error:?}")]
    Protocol { tag: u8, error: MessageError },

    #[error("bootloader erased slot {0} instead of {1}")]
    ErasedOther(u8, u8),

    #[error("slot {index} failed verification after update: {error:?}")]
    Verify { index: u8, error: SlotError },
}

pub struct Client {
    port: BufReader<Box<dyn SerialPort>>,
    reader: FrameReader,
}

impl Client {
    /// Open a UART connection at `path` and set up a Client
    pub fn open(path: Option<&str>) -> Result<Self, Error> {
        let port = match path {
            Some(p) => serialport::new(p, BAUD_RATE)
                .timeout(ANSWER_TIMEOUT)
                .open()?,
            None => {
                let p = find_port()?.unwrap();
                serialport::new(p, BAUD_RATE)
                    .timeout(ANSWER_TIMEOUT)
                    .open()?
            }
        };

        port.clear(serialport::ClearBuffer::Input)?;
        Ok(Self {
            port: BufReader::new(port),
            reader: FrameReader::new(),
        })
    }

    /// Send a Command via the UART port
    pub fn send(&mut self, cmd: Command) -> Result<(), Error> {
        let mut buf = [0u8; 1 + MAX_FRAME]; // first byte is packet delimiter 0x00
        let n = cmd.encode(&mut buf[1..]);
        let port = self.port.get_mut();
        port.write_all(&buf[..1 + n])?;
        port.flush()?;
        Ok(())
    }

    /// Get the next Event from the UART port
    fn get_next_event(&mut self, deadline: Instant) -> Result<Option<Event>, Error> {
        let mut frame_buf = [0u8; MAX_FRAME];
        let mut byte = [0u8; 1];
        loop {
            if Instant::now() >= deadline {
                return Ok(None);
            }
            match self.port.read(&mut byte) {
                Ok(1) => {}
                Ok(_) => continue,
                Err(err) if err.kind() == io::ErrorKind::TimedOut => continue,
                Err(err) => return Err(err.into()),
            }

            let Some(frame) = self.reader.push(byte[0]) else {
                continue;
            };
            // Discard error: can be noise
            let Ok((tag, payload)) = decode_frame(frame, &mut frame_buf) else {
                continue;
            };
            // Escalate this error: useful debugging information
            let event =
                Event::decode(tag, payload).map_err(|error| Error::Protocol { tag: tag, error })?;
            return Ok(Some(event));
        }
    }

    /// Reads events until `pick` accepts one or `deadline` passes
    fn wait_for<T>(
        &mut self,
        deadline: Instant,
        mut pick: impl FnMut(Event) -> Option<T>,
    ) -> Result<Option<T>, Error> {
        while let Some(event) = self.get_next_event(deadline)? {
            if let Some(value) = pick(event) {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    /// Requests a view of the slot table
    pub fn scan(&mut self) -> Result<Slots, Error> {
        let deadline = Instant::now() + RESEND_INTERVAL;
        loop {
            self.send(Command::List)?;
            let resend_at = (Instant::now() + ANSWER_TIMEOUT).min(deadline);
            let slots = self.wait_for(resend_at, |event| match event {
                Event::Slots(slots) => Some(slots),
                _ => None,
            })?;
            if let Some(slots) = slots {
                return Ok(slots);
            }
            if Instant::now() >= deadline {
                return Err(Error::Timeout(RESEND_INTERVAL));
            }
        }
    }

    pub fn boot_slot(&mut self, slot: Option<usize>) -> Result<SlotHeader, Error> {
        match slot {
            Some(slot) => {
                let n = u8::try_from(slot).map_err(|_| Error::NoSuchSlot(slot))?;
                self.send(Command::BootSlot(n))?;
            }
            None => {
                self.send(Command::Boot)?;
            }
        }

        let deadline = Instant::now() + ANSWER_TIMEOUT;
        let answer = self.wait_for(deadline, |event| match event {
            Event::BootPending(h) => Some(Ok(h)),
            Event::Error(err) => Some(Err(err)),
            _ => None,
        })?;

        match answer {
            Some(Ok(h)) if slot.is_none_or(|slot| h.slot_number == slot as u8) => Ok(h),
            Some(Ok(h)) => Err(Error::BootedOther(h.slot_number)),
            Some(Err(err)) => Err(Rejected(err)),
            None => Err(Error::Timeout(ANSWER_TIMEOUT)),
        }
    }

    pub fn select_slot(&mut self, slot: usize) -> Result<SlotHeader, Error> {
        let n = u8::try_from(slot).map_err(|_| Error::NoSuchSlot(slot))?;
        self.send(Command::Select(n))?;

        let deadline = Instant::now() + ANSWER_TIMEOUT;
        let answer = self.wait_for(deadline, |event| match event {
            Event::Selected(m) => Some(Ok(m)),
            Event::Error(err) => Some(Err(err)),
            _ => None,
        })?;

        match answer {
            Some(Ok(header)) => Ok(header),
            Some(Err(err)) => Err(Rejected(err)),
            None => Err(Error::Timeout(ANSWER_TIMEOUT)),
        }
    }

    pub fn erase_slot(&mut self, slot: usize) -> Result<u8, Error> {
        let n = u8::try_from(slot).map_err(|_| Error::NoSuchSlot(slot))?;
        self.send(Command::Erase(n))?;

        let deadline = Instant::now() + ERASE_TIMEOUT;
        let answer = self.wait_for(deadline, |event| match event {
            Event::Erased(erased_slot) => Some(Ok(erased_slot)),
            Event::Error(err) => Some(Err(err)),
            _ => None,
        })?;

        match answer {
            Some(Ok(erased_slot)) if erased_slot == n => Ok(erased_slot),
            Some(Ok(erased_slot)) => Err(Error::ErasedOther(erased_slot, n)),
            Some(Err(err)) => Err(Rejected(err)),
            None => Err(Error::Timeout(ERASE_TIMEOUT)),
        }
    }

    pub fn flash_slot(&mut self, slot: usize, image: &[u8]) -> Result<SlotHeader, Error> {
        let n = u8::try_from(slot).map_err(|_| Error::NoSuchSlot(slot))?;
        self.send(Command::Write {
            slot: slot as u8,
            size: image.len() as u32,
        })?;

        // TODO: transfer pingpong ahhhhh loop

        // DEBUG
        let deadline = Instant::now() + ERASE_TIMEOUT;
        let answer = self.wait_for(deadline, |event| match event {
            Event::Updated(slot_received) => Some(Ok(slot_received)),
            Event::Error(err) => Some(Err(err)),
            _ => None,
        })?;

        match answer {
            Some(Ok(Ok(header))) => Ok(header),
            Some(Ok(Err(error))) => Err(Error::Verify { index: n, error }),
            Some(Err(err)) => Err(Rejected(err)),
            None => Err(Error::Timeout(ERASE_TIMEOUT)),
        }
    }

    // TODO: more actions
    // TODO: split into module files?
}

/// Finds the USB UART ST-LINK port path
pub fn find_port() -> Result<Option<String>, Error> {
    Ok(serialport::available_ports()?
        .into_iter()
        .find_map(|port| match port.port_type {
            SerialPortType::UsbPort(usb) if usb.vid == ST_VID => Some(port.port_name),
            _ => None,
        }))
}
