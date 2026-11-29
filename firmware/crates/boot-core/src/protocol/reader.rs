use super::MAX_FRAME;

pub struct FrameReader {
    buf: [u8; MAX_FRAME],
    len: usize,
    overflowed: bool,
}

impl FrameReader {
    pub const fn new() -> Self {
        Self {
            buf: [0; MAX_FRAME],
            len: 0,
            overflowed: false,
        }
    }

    /// Feed a single byte, returns a frame once completed (without the 0x00 delimiter)
    pub fn push(&mut self, byte: u8) -> Option<&[u8]> {
        // Data byte
        if byte != 0 {
            if self.len < self.buf.len() {
                self.buf[self.len] = byte;
                self.len += 1;
            } else {
                self.overflowed = true;
            }
            return None;
        }

        // Delimiter encountered: reset and return accordingly
        let len = self.len;
        let overflowed = self.overflowed;
        self.reset();

        if overflowed || len == 0 {
            return None;
        }

        Some(&self.buf[..len])
    }

    /// Drop current frame
    pub fn reset(&mut self) {
        self.len = 0;
        self.overflowed = false;
    }
}

impl Default for FrameReader {
    fn default() -> Self {
        Self::new()
    }
}
