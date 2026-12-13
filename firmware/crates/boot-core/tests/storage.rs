//! Storage trait implementation for host side testing of
//! operations on the flash storage.

use boot_core::*;

pub struct MemStorage {
    base: u32,
    data: Vec<u8>,
}

impl MemStorage {
    // Empty flash: 0xFF
    pub fn erased() -> Self {
        Self {
            base: 0x0800_0000,
            data: vec![0xFF; 512 * 1024],
        }
    }

    pub fn flashed(slot: Slot, bin: &[u8]) -> Self {
        let mut storage = Self::erased();
        storage.load(slot, bin);
        storage
    }

    // Test shortcut: flash a binary into the storage
    pub fn load(&mut self, slot: Slot, bin: &[u8]) {
        let start = (slot.region.base - self.base) as usize;
        self.data[start..start + bin.len()].copy_from_slice(bin);
    }
}

impl Storage for MemStorage {
    type Error = ();
    fn read(&self, region: Region) -> &[u8] {
        let start = (region.base - self.base) as usize;
        &self.data[start..start + region.length as usize]
    }

    fn erase(&mut self, slot: &Slot) -> Result<(), Self::Error> {
        let start = (slot.region.base - self.base) as usize;
        self.data[start..start + slot.region.length as usize].fill(0xFF);
        Ok(())
    }

    fn write(&mut self, addr: u32, data: &[u8]) -> Result<(), Self::Error> {
        let start = (addr - self.base) as usize;
        let target = &mut self.data[start..start + data.len()];
        if target.iter().any(|&b| b != 0xFF) {
            // must be erased flash region
            return Err(());
        }
        target.copy_from_slice(data);
        Ok(())
    }
}
