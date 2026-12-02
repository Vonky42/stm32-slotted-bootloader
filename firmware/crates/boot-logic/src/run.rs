use super::{Indicator, MenuInput};
use boot_core::{Duration, Instant, Slots};

pub fn run(
    mut slots: Slots,
    input: &mut impl MenuInput,
    indicator: &mut impl Indicator,
    timeout: Option<Duration>,
    clock: impl Fn() -> Instant,
    // TODO: storage: impl Storage trait
) -> usize {
    todo!()
}
