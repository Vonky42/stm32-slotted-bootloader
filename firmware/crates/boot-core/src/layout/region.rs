use super::SECTORS;
use core::range::legacy::RangeInclusive;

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

    pub const fn from_sectors(sectors: RangeInclusive<usize>) -> Region {
        let (first, last) = (*sectors.start(), *sectors.end());
        assert!(first <= last && last <= SECTORS.len());
        let front = SECTORS[first];
        let last = SECTORS[last];
        Region {
            base: front.base,
            length: last.end() - front.base,
        }
    }

    pub const fn from_sector(sector: usize) -> Region {
        SECTORS[sector]
    }

    pub fn sectors(&self) -> RangeInclusive<usize> {
        let front = SECTORS
            .iter()
            .position(|s| s.base == self.base)
            .expect("region must start on a sector boundary");
        let last = SECTORS
            .iter()
            .position(|s| self.end() == s.end())
            .expect("region must end on a sector boundary");
        assert!(front <= last, "region end lies before its start");
        front..=last
    }
}
