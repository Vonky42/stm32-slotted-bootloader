use crate::{Instant, MenuCommand};

pub mod debounce;
pub mod single_button;
pub mod uart;

pub trait MenuInput {
    fn poll(&mut self, now: Instant) -> Option<MenuCommand>;
}
