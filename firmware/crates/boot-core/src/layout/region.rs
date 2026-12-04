use super::SECTORS;
use core::range::legacy::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Region {
    /// Base byte address
    pub base: u32,
    /// Length in bytes
    pub length: u32,
}

impl Region {
    pub const fn new(base: u32, length: u32) -> Self {
        Self { base, length }
    }

    pub const fn split_at(self, at: u32) -> (Region, Region) {
        assert!(at <= self.length);
        (
            Region::new(self.base, at),
            Region::new(self.base + at, self.length - at),
        )
    }

    pub const fn as_bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.base as *const u8, self.length as usize) }
    }

    pub const fn end(&self) -> u32 {
        self.base + self.length
    }

    pub const fn from_sectors(sectors: Range<usize>) -> Region {
        assert!(sectors.start < sectors.end && sectors.end <= SECTORS.len());
        let front = SECTORS[sectors.start];
        let last = SECTORS[sectors.end - 1];
        Region {
            base: front.base,
            length: last.end() - front.base,
        }
    }

    pub const fn from_sector(sector: usize) -> Region {
        SECTORS[sector]
    }

    pub fn sectors(&self) -> Range<u8> {
        let front = SECTORS
            .iter()
            .position(|s| s.base == self.base)
            .expect("region must start on a sector boundary");
        let last = SECTORS
            .iter()
            .position(|s| self.end() == s.end())
            .expect("region must end on a sector boundary");
        assert!(front <= last, "region end lies before its start");
        front as u8..last as u8 + 1
    }
}
