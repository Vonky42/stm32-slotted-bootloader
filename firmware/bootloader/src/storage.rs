use boot_core::{Region, Slot, Storage};
use stm32f4xx_hal::{flash::FlashExt, pac};

pub struct FlashStorage {
    flash: pac::FLASH,
}

impl FlashStorage {
    pub fn new(flash: pac::FLASH) -> Self {
        Self { flash }
    }
}

impl Storage for FlashStorage {
    type Error = stm32f4xx_hal::flash::Error;

    fn read(&self, region: Region) -> &[u8] {
        unsafe { core::slice::from_raw_parts(region.base as *const u8, region.length as usize) }
    }

    fn erase(&mut self, slot: &Slot) -> Result<(), Self::Error> {
        let mut unlocked = FlashExt::unlocked(&mut self.flash);
        for sector in slot.region.sectors() {
            unlocked
                .erase(sector)
                .inspect_err(|err| error!("flash erase: {:?}", defmt::Debug2Format(err)))?;
        }
        Ok(())
    }

    fn write(&mut self, addr: u32, data: &[u8]) -> Result<(), Self::Error> {
        todo!()
    }
}
