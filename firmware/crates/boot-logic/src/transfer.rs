use crate::{UartIndicator, UartInput};
use boot_core::{
    Command, CommandError, Duration, Event, HEADER_SIZE, Instant, Slot, SlotHeader, Storage,
};
pub const TRANSFER_FRAME_TIMEOUT: Duration = Duration::from_millis(2_000); // 2 s

pub fn run<R, W>(
    slot: &Slot,
    size: u32,
    storage: &mut impl Storage,
    uart_in: &mut UartInput<R>,
    uart_out: &mut UartIndicator<W>,
    clock: impl Fn() -> Instant,
) -> Result<(), CommandError>
where
    R: embedded_hal_nb::serial::Read<u8>,
    W: embedded_hal_nb::serial::Write<u8>,
{
    debug!("transfer run entered");

    // Check size
    if size > slot.region.length {
        debug!("[TRANSFER]: transfer size is larger that slot");
        return Err(CommandError::Flash);
    } else if size < HEADER_SIZE + 8 {
        debug!("[TRANSFER]: transfer size is smaller than slot header");
        return Err(CommandError::Flash);
    }

    // Erase the slot first. STM32 can only write 1 to 0 to so we need a clean slate of 0xFF
    // TODO: persistent storage can later avoid erase of already erased sectors
    storage.erase(slot).map_err(|_| {
        debug!("[TRANSFER]: erase of slot {} failed", slot.index);
        CommandError::Flash
    })?;

    uart_out.send(Event::Erased(slot.index as u8));

    let mut total: u32 = 0;
    let mut last_frame = clock();
    let mut header_buf = [0u8; size_of::<SlotHeader>()];
    loop {
        let now = clock();
        match uart_in.poll_command() {
            Some(Command::Data(bytes)) => {
                debug!("[TRANSFER]: data was {} bytes", &bytes.len());

                let offset = total as usize;
                total += bytes.len() as u32;
                last_frame = now;

                if total > size {
                    debug!("[TRANSFER]: received too many bytes");
                    return Err(CommandError::Flash);
                }

                // Store the header and only write last
                let split = size_of::<SlotHeader>()
                    .saturating_sub(offset)
                    .min(bytes.len());
                let (header, rest) = bytes.split_at(split);
                if !header.is_empty() {
                    header_buf[offset..offset + header.len()].copy_from_slice(header);
                }

                // Rest is application that should be written to flash immediately
                if !rest.is_empty() {
                    let addr = slot.region.base + (offset + split) as u32;
                    storage.write(addr, rest).map_err(|_| {
                        debug!("[TRANSFER]: write at {:#010x} failed", addr);
                        CommandError::Flash
                    })?;
                }

                uart_out.send(Event::Written { total });

                if total == size {
                    break;
                }
            }
            None => {
                if now - last_frame > TRANSFER_FRAME_TIMEOUT {
                    debug!("[TRANSFER]: frame timeout");
                    return Err(CommandError::Flash);
                }
            }
            _ => {
                debug!("[TRANSFER]: unexpected command");
                return Err(CommandError::Flash);
            }
        }
    }

    // Finally, write the header
    storage
        .write(slot.region.base, &header_buf)
        .map_err(|_| CommandError::Flash)?;

    debug!("[TRANSFER]: received {} bytes", &total);

    Ok(())
}
