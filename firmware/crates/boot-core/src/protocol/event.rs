use crate::{
    CommandError::{BadSize, Flash, InvalidSlot, NoSuchSlot, NoValidSlot, Timeout},
    HEADER_SIZE, SlotError, SlotHeader, Slots,
    protocol::err,
};

use super::{MessageError, encode_frame, tag};

/// Per-slot status byte
mod status {
    pub const OK: u8 = 0x00; // + 48 header bytes
    pub const EMPTY: u8 = 0x01; // -
    pub const BAD_MAGIC: u8 = 0x02; // + magic u32
    pub const BAD_HEADER_CRC: u8 = 0x03; // + stored u32, computed u32
    pub const WRONG_SLOT: u8 = 0x04; // + built_for u8, found_in u8
    pub const BAD_SIZE: u8 = 0x05; // + size u32
    pub const BAD_IMAGE_CRC: u8 = 0x06; // + stored u32, computed u32
    pub const BAD_VECTORS: u8 = 0x07; // + msp u32, rv u32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Event {
    /// Flash application slots as scanned and verified by the bootloader
    Slots(Slots),
    /// A boot is pending
    BootPending(SlotHeader),
    /// Slot selected
    Selected(SlotHeader),
    /// Some error has occured
    Error(CommandError),
    /// Erased specified flash slot
    Erased(u8),
    /// Sucessful write of received data plus the total written bytes in the current transfer
    Written { total: u32 },
    /// Slot has been updated
    Updated(Result<SlotHeader, SlotError>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CommandError {
    /// This slot does not hold a valid (bootable) application
    InvalidSlot { index: u8, error: SlotError },
    /// There is no valid application in any slot
    NoValidSlot,
    /// This slot does not exist / out-of-range
    NoSuchSlot(u8),
    /// Flash erase or write failed
    Flash,
    /// Image size doesn't fit the slot (or is too small)
    BadSize(u32),
    /// No data frame arrived within the transfer timeout
    Timeout,
}

const SLOT_PAYLOAD_MAX: usize = HEADER_SIZE as usize + 1;
const HEADER_LEN: usize = size_of::<SlotHeader>();

impl Event {
    pub fn encode(&self, dst: &mut [u8]) -> usize {
        let mut buf = [0u8; SLOT_PAYLOAD_MAX];
        let (tag, len) = match self {
            Event::Slots(slots) => (tag::SLOTS, encode_slots(slots, &mut buf)),
            Event::BootPending(header) => {
                buf[..HEADER_LEN].copy_from_slice(&header.as_bytes());
                (tag::BOOT_PENDING, HEADER_LEN)
            }
            Event::Selected(header) => {
                buf[..HEADER_LEN].copy_from_slice(&header.as_bytes());
                (tag::SELECTED, HEADER_LEN)
            }
            Event::Updated(slot) => {
                let n = encode_slot(slot, &mut buf);
                (tag::UPDATED, n)
            }
            Event::Written { total } => {
                buf[..4].copy_from_slice(&total.to_le_bytes());
                (tag::WRITTEN, 4)
            }

            // Command errors
            Event::Error(error) => {
                let len = match error {
                    InvalidSlot { index, error } => {
                        buf[0] = err::INVALID_SLOT;
                        buf[1] = *index;
                        let n = encode_slot(&Err(*error), &mut buf[2..]);
                        2 + n
                    }
                    NoValidSlot => {
                        buf[0] = err::NO_VALID_SLOT;
                        1
                    }
                    NoSuchSlot(index) => {
                        buf[0] = err::NO_SUCH_SLOT;
                        buf[1] = *index;
                        2
                    }
                    Flash => {
                        buf[0] = err::FLASH;
                        1
                    }
                    BadSize(size) => {
                        buf[0] = err::BAD_SIZE;
                        buf[1..5].copy_from_slice(&size.to_le_bytes());
                        5
                    }
                    Timeout => {
                        buf[0] = err::TIMEOUT;
                        1
                    }
                };
                (tag::COMMAND_ERROR, len)
            }
            Event::Erased(slot) => {
                buf[0] = *slot;
                (tag::ERASED, 1)
            }
        };
        encode_frame(tag, &buf[..len], dst)
    }

    pub fn decode(tag: u8, mut payload: &[u8]) -> Result<Self, MessageError> {
        match tag {
            tag::COMMAND_ERROR => decode_command_error(payload).map(Event::Error),
            tag::SLOTS => decode_slots(payload).map(Event::Slots),
            tag::BOOT_PENDING => {
                let bytes: &[u8; HEADER_LEN] =
                    payload.try_into().map_err(|_| MessageError::BadLength)?;
                Ok(Event::BootPending(SlotHeader::from_bytes(bytes)))
            }
            tag::SELECTED => {
                let bytes: &[u8; HEADER_LEN] =
                    payload.try_into().map_err(|_| MessageError::BadLength)?;
                Ok(Event::Selected(SlotHeader::from_bytes(bytes)))
            }
            tag::ERASED => match single_byte(&payload) {
                Ok(slot) => Ok(Event::Erased(slot)),
                Err(e) => Err(e),
            },
            tag::UPDATED => {
                let slot = decode_slot(&mut payload)?;
                if !payload.is_empty() {
                    return Err(MessageError::BadLength);
                }
                Ok(Event::Updated(slot))
            }
            tag::WRITTEN => {
                let bytes: [u8; 4] = payload.try_into().map_err(|_| MessageError::BadLength)?;
                Ok(Event::Written {
                    total: u32::from_le_bytes(bytes),
                })
            }
            other => Err(MessageError::UnknownTag(other)),
        }
    }
}

fn decode_command_error(payload: &[u8]) -> Result<CommandError, MessageError> {
    let mut rest = payload;
    let [err_code] = *take::<1>(&mut rest)?;

    let error = match err_code {
        err::INVALID_SLOT => {
            let [slot] = *take::<1>(&mut rest)?;
            match decode_slot(&mut rest)? {
                Err(slot_error) => CommandError::InvalidSlot {
                    index: slot,
                    error: slot_error,
                },
                Ok(_) => return Err(MessageError::BadStatus(status::OK)),
            }
        }
        err::NO_VALID_SLOT => CommandError::NoValidSlot,
        err::NO_SUCH_SLOT => return Ok(CommandError::NoSuchSlot(single_byte(rest)?)),
        err::FLASH => CommandError::Flash,
        err::BAD_SIZE => {
            let size = u32::from_le_bytes(*take::<4>(&mut rest)?);
            CommandError::BadSize(size)
        }
        err::TIMEOUT => CommandError::Timeout,
        other => return Err(MessageError::BadStatus(other)),
    };

    if !rest.is_empty() {
        return Err(MessageError::BadLength);
    }
    Ok(error)
}

fn single_byte(payload: &[u8]) -> Result<u8, MessageError> {
    match payload {
        [b] => Ok(*b),
        _ => Err(MessageError::BadLength),
    }
}

fn encode_slots(slots: &Slots, dst: &mut [u8]) -> usize {
    let mut n = 0;
    for slot in slots {
        n += encode_slot(slot, &mut dst[n..]);
    }
    n
}

fn encode_slot(slot: &Result<SlotHeader, SlotError>, dst: &mut [u8]) -> usize {
    let header;
    let mut buf = [0u8; 8]; // at most two u32 required
    let (status, fields): (u8, &[u8]) = match slot {
        Ok(h) => {
            header = h.as_bytes();
            (status::OK, &header)
        }
        Err(SlotError::Empty) => (status::EMPTY, &[]),
        Err(SlotError::BadMagic(magic)) => {
            buf[..4].copy_from_slice(&magic.to_le_bytes());
            (status::BAD_MAGIC, &buf[..4])
        }
        Err(SlotError::BadHeaderCrc { stored, computed }) => {
            buf[..4].copy_from_slice(&stored.to_le_bytes());
            buf[4..8].copy_from_slice(&computed.to_le_bytes());
            (status::BAD_HEADER_CRC, &buf[..8])
        }
        Err(SlotError::WrongSlot {
            built_for,
            found_in,
        }) => {
            buf[0] = *built_for;
            buf[1] = *found_in;
            (status::WRONG_SLOT, &buf[..2])
        }
        Err(SlotError::BadSize(size)) => {
            buf[..4].copy_from_slice(&size.to_le_bytes());
            (status::BAD_SIZE, &buf[..4])
        }
        Err(SlotError::BadImageCrc { stored, computed }) => {
            buf[..4].copy_from_slice(&stored.to_le_bytes());
            buf[4..8].copy_from_slice(&computed.to_le_bytes());
            (status::BAD_IMAGE_CRC, &buf[..8])
        }
        Err(SlotError::BadVectors { msp, rv }) => {
            buf[..4].copy_from_slice(&msp.to_le_bytes());
            buf[4..8].copy_from_slice(&rv.to_le_bytes());
            (status::BAD_VECTORS, &buf[..8])
        }
    };
    dst[0] = status;
    dst[1..1 + fields.len()].copy_from_slice(fields);
    1 + fields.len()
}

fn decode_slots(payload: &[u8]) -> Result<Slots, MessageError> {
    let mut rest = payload;
    let mut slots: Slots = core::array::from_fn(|_| Err(SlotError::Empty));
    for slot in &mut slots {
        *slot = decode_slot(&mut rest)?;
    }
    if !rest.is_empty() {
        return Err(MessageError::BadLength);
    }
    Ok(slots)
}

fn decode_slot(rest: &mut &[u8]) -> Result<Result<SlotHeader, SlotError>, MessageError> {
    let [status] = *take::<1>(rest)?;
    Ok(match status {
        status::OK => Ok(SlotHeader::from_bytes(take::<HEADER_LEN>(rest)?)),
        status::EMPTY => Err(SlotError::Empty),
        status::BAD_MAGIC => Err(SlotError::BadMagic(take_u32(rest)?)),
        status::BAD_HEADER_CRC => Err(SlotError::BadHeaderCrc {
            stored: take_u32(rest)?,
            computed: take_u32(rest)?,
        }),
        status::WRONG_SLOT => {
            let [built_for, found_in] = *take::<2>(rest)?;
            Err(SlotError::WrongSlot {
                built_for,
                found_in,
            })
        }
        status::BAD_SIZE => Err(SlotError::BadSize(take_u32(rest)?)),
        status::BAD_IMAGE_CRC => Err(SlotError::BadImageCrc {
            stored: take_u32(rest)?,
            computed: take_u32(rest)?,
        }),
        status::BAD_VECTORS => Err(SlotError::BadVectors {
            msp: take_u32(rest)?,
            rv: take_u32(rest)?,
        }),
        other => return Err(MessageError::BadStatus(other)),
    })
}

/// Splits `N` bytes off the front of `rest`, or fails with `BadLength`.
fn take<'a, const N: usize>(rest: &mut &'a [u8]) -> Result<&'a [u8; N], MessageError> {
    let (head, tail) = rest
        .split_first_chunk::<N>()
        .ok_or(MessageError::BadLength)?;
    *rest = tail;
    Ok(head)
}

/// Take a u32
fn take_u32(rest: &mut &[u8]) -> Result<u32, MessageError> {
    Ok(u32::from_le_bytes(*take::<4>(rest)?))
}
