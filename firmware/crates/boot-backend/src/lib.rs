#![no_std]

#[macro_use]
mod fmt;

pub mod boot;
pub mod clock;

pub use boot::jump_to_slot;
