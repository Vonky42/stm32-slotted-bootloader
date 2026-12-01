use super::{MessageError, encode_frame, tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Command {
    /// List the slots (scan slots)
    List,
    Boot(u8),
    Select(u8),
    // TODO
}

impl Command {
    /// Encodes the command as a complete frame (including 0x00 delimiter)
    pub fn encode(&self, dst: &mut [u8]) -> usize {
        // will probably need a buffer here
        let (tag, payload): (u8, &[u8]) = match self {
            Command::List => (tag::LIST, &[]),
            Command::Boot(slot) => (tag::BOOT, &[*slot]),
            Command::Select(slot) => (tag::SELECT, &[*slot]),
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
            tag::BOOT => match payload {
                &[slot] => Ok(Command::Boot(slot)),
                _ => Err(MessageError::BadLength),
            },
            tag::SELECT => match payload {
                &[slot] => Ok(Command::Select(slot)),
                _ => Err(MessageError::BadLength),
            },
            other => Err(MessageError::UnknownTag(other)),
        }
    }
}
