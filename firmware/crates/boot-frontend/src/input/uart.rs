use super::{MenuCommand, MenuInput};
use boot_core::{Command, FrameReader, Instant, MAX_FRAME, decode_frame};
use embedded_hal_nb::serial::Error as _;
use embedded_hal_nb::{self, nb, serial::ErrorKind};

pub struct UartInput<R> {
    rx: R,
    reader: FrameReader,
    buf: [u8; MAX_FRAME],
}

impl<R: embedded_hal_nb::serial::Read<u8>> UartInput<R> {
    pub fn new(rx: R, reader: FrameReader) -> Self {
        Self {
            rx,
            reader,
            buf: [0x00; MAX_FRAME],
        }
    }
}

impl<R: embedded_hal_nb::serial::Read<u8>> MenuInput for UartInput<R> {
    fn poll(&mut self, _now: Instant) -> Option<MenuCommand> {
        loop {
            let byte = match self.rx.read() {
                Ok(byte) => byte,
                Err(nb::Error::WouldBlock) => {
                    return None; // nothing more to read
                }
                Err(nb::Error::Other(err)) => {
                    if err.kind() == ErrorKind::Overrun {
                        debug!("UART: byte lost!");
                    }
                    self.reader.reset();
                    continue; // next byte
                }
            };

            let Some(frame) = self.reader.push(byte) else {
                continue; // no complete frame yet
            };

            let Ok((tag, payload)) = decode_frame(frame, &mut self.buf) else {
                debug!("UART: corrupt frame!");
                continue; // corrupt frame
            };
            match Command::decode(tag, payload) {
                Ok(cmd) => {
                    debug!("[UART]: serving command: {}", MenuCommand::from(cmd));
                    return Some(cmd.into());
                }
                Err(err) => {
                    debug!("UART: bad command {}", err);
                }
            }
        }
    }
}
