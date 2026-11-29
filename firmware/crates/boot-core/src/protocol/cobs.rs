#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CobsError {
    /// A 0x00 byte inside the input
    ZeroByte,
    /// A code byte points past the end of the input
    Truncated,
    /// `dst` is too small for the decoded data
    BufferTooSmall,
}

/// Encodes `src` into `dst` using COBS. Returns bytes written
pub fn cobs_encode(src: &[u8], dst: &mut [u8]) -> usize {
    let mut code_idx = 0;
    let mut out = 1;
    let mut code: u8 = 1;

    for (i, &byte) in src.iter().enumerate() {
        if byte == 0 {
            // Zero-byte: mark codeword position
            dst[code_idx] = code;
            code_idx = out;
            out += 1;
            code = 1;
        } else {
            // Write data bytes
            dst[out] = byte;
            out += 1;
            code += 1;

            if code == 0xFF && i + 1 < src.len() {
                dst[code_idx] = code;
                code_idx = out;
                out += 1;
                code = 1;
            }
        }
    }
    dst[code_idx] = code;
    out
}

/// Decode `src` into `dst` using COBS. Returns bytes written or CobsError
pub fn cobs_decode(src: &[u8], dst: &mut [u8]) -> Result<usize, CobsError> {
    use crate::protocol::cobs::CobsError::*;

    if src.is_empty() {
        return Err(Truncated);
    }

    let mut read = 0;
    let mut write = 0;

    while read < src.len() {
        // Code byte
        let code = src[read];
        if code == 0 {
            return Err(ZeroByte);
        }
        read += 1;

        // Code - 1 data bytes
        let len = code as usize - 1;
        let block = src.get(read..read + len).ok_or(Truncated)?;
        if block.contains(&0) {
            return Err(ZeroByte);
        }
        dst.get_mut(write..write + len)
            .ok_or(BufferTooSmall)?
            .copy_from_slice(block);

        read += len;
        write += len;

        // A zero byte follows
        if code < 0xFF && read < src.len() {
            *dst.get_mut(write).ok_or(BufferTooSmall)? = 0;
            write += 1;
        }
    }

    Ok(write)
}
