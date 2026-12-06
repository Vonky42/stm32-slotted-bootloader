use crate::fmt::Debug2Format;
use boot_core::{FLASH_BASE, Region, Slot, Storage};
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
        let start = region.base as usize - self.flash.address();
        &self.flash.read()[start..start + region.length as usize]
    }

    fn erase(&mut self, slot: &Slot) -> Result<(), Self::Error> {
        let mut unlocked = FlashExt::unlocked(&mut self.flash);
        for sector in slot.region.sectors() {
            unlocked
                .erase(sector as u8)
                .inspect_err(|err| error!("flash erase: {:?}", Debug2Format(err)))?;
        }
        Ok(())
    }

    fn write(&mut self, addr: u32, data: &[u8]) -> Result<(), Self::Error> {
        if data.is_empty() {
            return Ok(());
        }

        let mut unlocked = FlashExt::unlocked(&mut self.flash);

        unlocked
            .program((addr - FLASH_BASE) as usize, data.iter())
            .inspect_err(|err| error!("flash write: {:?}", Debug2Format(err)))?;

        Ok(())
    }
}
