//! Tests for `validate.rs`
//!
//! Slot flash memory contents need to be correctly checked
//! or flagged as being erroneous.

use crate::storage::MemStorage;
use boot_core::*;

#[test]
fn valid_image() {
    let slot: Slot = SLOTS[3];
    assert!(validate(&MemStorage::flashed(slot, &make_image(slot)), slot).is_ok())
}

#[test]
fn empty_slot() {
    assert_eq!(
        validate(&MemStorage::erased(), SLOTS[2]),
        Err(SlotError::Empty)
    )
}

#[test]
fn bad_image_crc() {
    let slot: Slot = SLOTS[1];
    let mut bin = make_image(slot);
    bin[HEADER_SIZE as usize + 12] ^= 1;
    assert!(matches!(
        validate(&MemStorage::flashed(slot, &bin), slot),
        Err(SlotError::BadImageCrc { .. })
    ))
}

#[test]
fn bad_header_crc() {
    let slot: Slot = SLOTS[1];
    let mut bin = make_image(slot);
    bin[12] ^= 1;
    assert!(matches!(
        validate(&MemStorage::flashed(slot, &bin), slot),
        Err(SlotError::BadHeaderCrc { .. })
    ))
}

#[test]
fn bad_magic() {
    let slot: Slot = SLOTS[1];
    let mut bin = make_image(slot);
    bin[0] ^= 1;
    assert!(matches!(
        validate(&MemStorage::flashed(slot, &bin), slot),
        Err(SlotError::BadMagic { .. })
    ))
}

#[test]
fn wrong_slot() {
    let flashed_slot: Slot = SLOTS[1];
    let built_slot: Slot = SLOTS[2];
    let bin = make_image(built_slot);
    assert!(matches!(
        validate(&MemStorage::flashed(flashed_slot, &bin), flashed_slot),
        Err(SlotError::WrongSlot { .. })
    ))
}

#[test]
fn bad_size() {
    let slot = SLOTS[0];
    let mut bin = make_image(slot);
    let too_big = slot.application_region().length + 1;
    let mut header = SlotHeader::from_bytes(bin.first_chunk().unwrap());
    header.image_size = too_big;
    header.header_crc = header_crc(header.as_bytes());
    bin[..header.as_bytes().len()].copy_from_slice(header.as_bytes());

    assert_eq!(
        validate(&MemStorage::flashed(slot, &bin), slot),
        Err(SlotError::BadSize(too_big))
    );
}

#[test]
fn bad_vectors() {
    let slot = SLOTS[1];
    let mut bin = make_image(slot);
    let rv_at = HEADER_SIZE as usize + 4;
    let rv = slot.application_region().base + 8;
    bin[rv_at..rv_at + 4].copy_from_slice(&rv.to_le_bytes());
    let (header, application) = bin.split_at_mut(HEADER_SIZE as usize);
    patch(header, application);

    assert!(matches!(
        validate(&MemStorage::flashed(slot, &bin), slot),
        Err(SlotError::BadVectors { .. })
    ));
}

// += Helpers =+

/// Build a dummy binary
fn make_image(slot: Slot) -> Vec<u8> {
    let hdr = HEADER_SIZE as usize;
    let application = slot.application_region().base;

    let mut bin = vec![0xFF; hdr];
    let header =
        SlotHeader::unpatched(slot.index as u8, "test_binary", pack_version("0", "1", "0"));
    bin[..header.as_bytes().len()].copy_from_slice(header.as_bytes());

    bin.extend_from_slice(&RAM.end().to_le_bytes());
    bin.extend_from_slice(&((application + 8) | 1).to_le_bytes());
    let fake_code: [u8; 256] = std::array::from_fn(|i| i as u8);
    bin.extend_from_slice(&fake_code);

    let (header, application) = bin.split_at_mut(hdr);
    patch(header, application);
    bin
}
