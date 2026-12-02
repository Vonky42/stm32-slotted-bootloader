use super::{Region, Slot};

pub trait Storage {
    type Error: core::fmt::Debug;

    /// Read bytes from `region`
    fn read(&self, region: Region) -> &[u8];

    /// Erase a slot/sector (erased is 0xFF)
    fn erase(&mut self, slot: &Slot) -> Result<(), Self::Error>;

    /// Write `data` at absolute address `addr`
    fn write(&mut self, addr: u32, data: &[u8]) -> Result<(), Self::Error>;
}
