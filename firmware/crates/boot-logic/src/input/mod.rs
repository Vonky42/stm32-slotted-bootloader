use crate::MenuCommand;
use boot_core::Instant;

pub mod debounce;
pub mod single_button;
pub mod uart;

pub trait MenuInput {
    fn poll(&mut self, now: Instant) -> Option<MenuCommand>;
}

impl<A: MenuInput, B: MenuInput> MenuInput for (A, B) {
    fn poll(&mut self, now: Instant) -> Option<MenuCommand> {
        self.0.poll(now).or_else(|| self.1.poll(now))
    }
}
