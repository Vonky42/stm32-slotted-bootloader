use crate::{UartInput, indicator::uart::UartIndicator, menu::FlashOperation, transfer};

use super::{Action, BootMenu, Indicator, MenuInput};
use boot_core::{CommandError, Duration, Event, Instant, Slots, Storage, scan_slots, validate};

pub fn run<L, W, B, R>(
    mut slots: Slots,
    input: &mut (B, UartInput<R>),
    indicator: &mut (L, UartIndicator<W>),
    timeout: Option<Duration>,
    clock: impl Fn() -> Instant,
    mut storage: impl Storage,
) -> usize
where
    L: Indicator,
    W: embedded_hal_nb::serial::Write<u8>,
    B: MenuInput,
    R: embedded_hal_nb::serial::Read<u8>,
{
    loop {
        // Obtain action from bootloader menu (user/host)
        let mut menu = BootMenu::new(slots, clock(), timeout);
        menu.show(&mut indicator.0, clock()); // drive only the LED indicator on startup
        let action: Action = menu.run(input, indicator, &clock);

        // Handle `action` logic
        match action {
            Action::Boot(slot_to_boot) => {
                indicator.flush();
                return slot_to_boot;
            }
            Action::Flash(FlashOperation::Erase { slot }) => {
                // Report on what happened
                match storage.erase(&slot) {
                    Ok(_) => indicator.1.send(Event::Erased(slot.index as u8)),
                    Err(_) => {
                        debug!("erase of slot {} failed", slot.index);
                        indicator.1.send(Event::Error(CommandError::Flash));
                    }
                }

                // Update the slots entry after the operation
                let scanned = validate(&storage, slot);
                slots[slot.index as usize] = scanned;
            }
            Action::Flash(FlashOperation::Flash { slot, size }) => {
                indicator.show_updating(clock());

                let transfer = transfer::run(
                    &slot,
                    size,
                    &mut storage,
                    &mut input.1,
                    &mut indicator.1,
                    &clock,
                );

                // Update the slots entry after the operation
                let scanned = validate(&storage, slot);
                slots[slot.index as usize] = scanned;

                // Report on what happened
                let event = match transfer {
                    Err(err) => Event::Error(err),
                    Ok(()) => Event::Updated(scanned),
                };

                indicator.1.send(event);
            }
        }
    }
}
