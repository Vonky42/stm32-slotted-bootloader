mod cobs;
mod command;
mod event;
mod frame;
mod reader;

pub use command::Command;
pub use event::Event;
pub use frame::{FrameError, MAX_FRAME, MAX_PAYLOAD, decode_frame, encode_frame};
pub use reader::FrameReader;

mod tag {
    // Commands
    pub const LIST: u8 = 0x01;
    pub const BOOT: u8 = 0x02;
    pub const SELECT: u8 = 0x03;

    // Events
    pub const SLOTS: u8 = 0x81;
    pub const BOOT_PENDING: u8 = 0x82;
    pub const SELECTED: u8 = 0x83;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MessageError {
    UnknownTag(u8),
    BadLength,
    BadStatus(u8),
}
