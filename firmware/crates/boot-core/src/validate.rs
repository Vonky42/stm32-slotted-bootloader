use crate::{
    ERASED, RAM, Region, SLOT_COUNT, SLOT_MAGIC, Slot, SlotHeader, Storage, header_crc, image_crc,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SlotError {
    Empty,
    BadMagic(u32),
    BadHeaderCrc { stored: u32, computed: u32 },
    WrongSlot { built_for: u8, found_in: u8 },
    BadSize(u32),
    BadImageCrc { stored: u32, computed: u32 },
    BadVectors { msp: u32, rv: u32 },
}

pub type Slots = [Result<SlotHeader, SlotError>; SLOT_COUNT];

pub fn validate_header(slot: Slot, header: &SlotHeader) -> Result<SlotHeader, SlotError> {
    use SlotError::*;

    // Magic
    match header.magic {
        ERASED => return Err(Empty),
        SLOT_MAGIC => {}
        other => return Err(BadMagic(other)),
    };

    // Header CRC
    let computed: u32 = header_crc(header.as_bytes());
    if computed != header.header_crc {
        return Err(BadHeaderCrc {
            stored: header.header_crc,
            computed,
        });
    }

    // Valid header CRC: the remaining header fields can now be trusted

    // Built for this slot?
    if header.slot_number != slot.index as u8 {
        return Err(WrongSlot {
            built_for: header.slot_number,
            found_in: slot.index as u8,
        });
    }

    Ok(*header)
}

pub fn validate_image(
    slot: Slot,
    header: &SlotHeader,
    image: &[u8],
) -> Result<SlotHeader, SlotError> {
    use SlotError::*;
    let application = slot.application_region();

    // Image size
    if image.len() != header.image_size as usize || image.len() < 8 {
        return Err(BadSize(header.image_size));
    }

    // Image CRC
    let computed: u32 = image_crc(image);
    if computed != header.image_crc {
        return Err(BadImageCrc {
            stored: header.image_crc,
            computed,
        });
    }

    // Vector table
    // let msp: u32 = unsafe { (application.base as *const u32).read() };
    // let rv: u32 = unsafe { (application.base as *const u32).add(1).read() };
    let msp = u32::from_le_bytes(image[0..4].try_into().unwrap());
    let rv = u32::from_le_bytes(image[4..8].try_into().unwrap());

    let msp_ok: bool = msp > RAM.base && msp <= RAM.base + RAM.length && msp % 8 == 0;
    let reset_target: u32 = rv & !1;
    let rv_ok: bool = rv & 0b1 > 0
        && reset_target >= application.base
        && reset_target < application.base + header.image_size;
    if !(msp_ok && rv_ok) {
        return Err(BadVectors { msp, rv });
    }

    Ok(*header)
}

pub fn validate(storage: &impl Storage, slot: Slot) -> Result<SlotHeader, SlotError> {
    // Validate header
    let header_bytes = storage
        .read(slot.header_region())
        .first_chunk()
        .expect("header region is larger than SlotHeader");
    let header = SlotHeader::from_bytes(header_bytes);
    validate_header(slot, &header)?;

    // Validate image size (must fit)
    let application = slot.application_region();
    if header.image_size > application.length {
        return Err(SlotError::BadSize(header.image_size));
    }

    // Validate image
    let image = storage.read(Region {
        base: application.base,
        length: header.image_size,
    });
    validate_image(slot, &header, image)?;
    Ok(header)
}
