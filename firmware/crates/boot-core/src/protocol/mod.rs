mod cobs;
mod command;
mod event;
mod frame;
mod reader;

pub use command::Command;
pub use event::{CommandError, Event};
pub use frame::{FrameError, MAX_FRAME, MAX_PAYLOAD, MAX_RAW, decode_frame, encode_frame};
pub use reader::FrameReader;

mod tag {
    // Commands
    pub const LIST: u8 = 0x01;
    pub const BOOT: u8 = 0x02;
    pub const SELECT: u8 = 0x03;
    pub const ERASE: u8 = 0x04;
    pub const WRITE: u8 = 0x05;
    pub const DATA: u8 = 0x06;
    // pub const ABORT: u8 = 0x07;

    // Events
    pub const SLOTS: u8 = 0x81;
    pub const BOOT_PENDING: u8 = 0x82;
    pub const SELECTED: u8 = 0x83;
    pub const COMMAND_ERROR: u8 = 0x84;
    pub const ERASED: u8 = 0x85;
    pub const WRITTEN: u8 = 0x86;
    pub const UPDATED: u8 = 0x87;
}

mod err {
    pub const INVALID_SLOT: u8 = 0x01;
    pub const NO_VALID_SLOT: u8 = 0x02;
    pub const NO_SUCH_SLOT: u8 = 0x03;
    pub const FLASH: u8 = 0x04;
    pub const BAD_SIZE: u8 = 0x05;
    pub const TIMEOUT: u8 = 0x06;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MessageError {
    UnknownTag(u8),
    BadLength,
    BadStatus(u8),
}
