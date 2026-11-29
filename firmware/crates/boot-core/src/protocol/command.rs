use super::{MessageError, encode_frame, tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Command {
    /// List the slots (scan slots)
    List,
    // TODO
}

impl Command {
    /// Encodes the command as a complete frame (including 0x00 delimiter)
    pub fn encode(&self, dst: &mut [u8]) -> usize {
        // will probably need a buffer here
        let (tag, payload): (u8, &[u8]) = match self {
            Command::List => (tag::LIST, &[]),
        };
        encode_frame(tag, payload, dst)
    }

    /// Builds a command from a decoded frame
    pub fn decode(tag: u8, payload: &[u8]) -> Result<Self, MessageError> {
        match tag {
            tag::LIST => {
                if !payload.is_empty() {
                    return Err(MessageError::BadLength);
                }
                Ok(Command::List)
            }
            other => Err(MessageError::UnknownTag(other)),
        }
    }
}
