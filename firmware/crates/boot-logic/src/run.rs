use crate::{indicator::uart::UartIndicator, menu::FlashOperation};

use super::{Action, BootMenu, Indicator, MenuInput};
use boot_core::{Duration, Instant, Slots, Storage, scan_slots};

pub fn run<L, W>(
    mut slots: Slots,
    input: &mut impl MenuInput,
    indicator: &mut (L, UartIndicator<W>),
    timeout: Option<Duration>,
    clock: impl Fn() -> Instant,
    storage: impl Storage,
) -> usize
where
    L: Indicator,
    W: embedded_hal_nb::serial::Write<u8>,
{
    loop {
        // Obtain action from bootloader menu (user/host)
        let action: Action = BootMenu::run(slots, input, indicator, timeout, &clock);

        // Handle `action` logic
        match action {
            Action::Boot(slot_to_boot) => {
                indicator.flush();
                return slot_to_boot;
            }
            // TODO: DEBUG
            Action::Flash(FlashOperation::Erase { slot }) => {
                indicator.1.send(boot_core::Event::Erased(slot as u8));
            }
            _ => {}
        }

        slots = scan_slots(&storage);
    }
}
