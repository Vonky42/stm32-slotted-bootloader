use crate::{indicator::uart::UartIndicator, menu::FlashOperation};

use super::{Action, BootMenu, Indicator, MenuInput};
use boot_core::{CommandError, Duration, Event, Instant, Slots, Storage, scan_slots};

pub fn run<L, W>(
    mut slots: Slots,
    input: &mut impl MenuInput,
    indicator: &mut (L, UartIndicator<W>),
    timeout: Option<Duration>,
    clock: impl Fn() -> Instant,
    mut storage: impl Storage,
) -> usize
where
    L: Indicator,
    W: embedded_hal_nb::serial::Write<u8>,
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
            // TODO: DEBUG
            Action::Flash(FlashOperation::Erase { slot }) => match storage.erase(&slot) {
                Ok(_) => indicator.1.send(Event::Erased(slot.index)),
                Err(err) => {
                    debug!("erase of slot {} failed", slot.index);
                    indicator.1.send(Event::Error(CommandError::Flash));
                }
            },
            // Action::Flash(FlashOperation::Flash { slot, size })
            _ => {}
        }

        slots = scan_slots(&storage);
    }
}
