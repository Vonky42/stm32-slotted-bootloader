use super::Region;

pub const SLOT_COUNT: usize = 4;
pub const HEADER_SIZE: u32 = 0x200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Slot {
    pub index: usize,
    pub region: Region,
}

impl Slot {
    pub const fn new(index: usize, region: Region) -> Self {
        Self { index, region }
    }

    pub const fn header_region(self) -> Region {
        self.region.split_at(HEADER_SIZE).0
    }
    pub const fn application_region(self) -> Region {
        self.region.split_at(HEADER_SIZE).1
    }

    pub fn from_index(index: usize) -> Option<Slot> {
        SLOTS.get(index).copied()
    }
}

/// Indexed application `Slot` flash memory Regions
pub const SLOTS: [Slot; SLOT_COUNT] = [
    Slot::new(0, Region::from_sector(4)),
    Slot::new(1, Region::from_sector(5)),
    Slot::new(2, Region::from_sector(6)),
    Slot::new(3, Region::from_sector(7)),
];
