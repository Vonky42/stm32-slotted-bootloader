use crate::{
    crc::crc32,
    protocol::cobs::{cobs_decode, cobs_encode},
};

pub const CRC_LEN: usize = 4;
pub const MAX_PAYLOAD: usize = 1024;
pub const MAX_RAW: usize = 1 + MAX_PAYLOAD + CRC_LEN;
pub const MAX_FRAME: usize = (MAX_RAW + MAX_RAW / 254 + 1) + 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FrameError {
    /// Invalid COBS encoding
    Cobs,
    /// Shorter than opcode + CRC
    TooShort,
    /// CRC mismatch
    Crc,
}

/// Encodes `[tag][payload][crc32]` as one COBS frame including the trailing 0x00 delimiter. Returns the number of bytes written
pub fn encode_frame(tag: u8, payload: &[u8], dst: &mut [u8]) -> usize {
    // Raw frame: [opcode][payload]
    let mut raw = [0u8; MAX_RAW];
    raw[0] = tag;
    let body_len = 1 + payload.len();
    raw[1..body_len].copy_from_slice(payload);

    // CRC over raw frame
    let crc: u32 = crc32(&raw[..body_len]);
    raw[body_len..body_len + CRC_LEN].copy_from_slice(&crc.to_le_bytes());
    let raw_len = body_len + CRC_LEN;

    // COBS endcoding
    let n = cobs_encode(&raw[..raw_len], dst);
    dst[n] = 0x00;
    n + 1
}

/// Decodes one frame. The frame does *not* include the 0x00 delimeter. The decoded bytes are placed into `dst` and a borrow is returned.
pub fn decode_frame<'a>(frame: &[u8], dst: &'a mut [u8]) -> Result<(u8, &'a [u8]), FrameError> {
    use crate::protocol::FrameError::*;

    // Decode COBS
    let n = cobs_decode(frame, dst).map_err(|_| Cobs)?;
    let raw = &dst[..n];

    if raw.len() < 1 + CRC_LEN {
        return Err(TooShort);
    }

    // Check CRC over the raw frame
    let (body, crc) = raw.split_at(raw.len() - CRC_LEN);
    let received = u32::from_le_bytes(crc.try_into().unwrap());
    if crc32(body) != received {
        return Err(Crc);
    }

    // Split body into opcode and payload
    let (&tag, payload) = body.split_first().unwrap();
    Ok((tag, payload))
}
