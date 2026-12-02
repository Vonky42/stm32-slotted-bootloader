use super::{MessageError, encode_frame, tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Command {
    /// List the slots (scan slots)
    List,
    /// Boot into the specified slot
    BootSlot(u8),
    /// Select the specified slot
    Select(u8),
    /// Boot into the currently selected slot
    Boot,
    /// Erase the specific flash slot
    Erase(u8),
    // /// Enter transfer mode to flash a slot
    // Update { slot: u8, size: u32 },
}

impl Command {
    /// Encodes the command as a complete frame (including 0x00 delimiter)
    pub fn encode(&self, dst: &mut [u8]) -> usize {
        // will probably need a buffer here
        let (tag, payload): (u8, &[u8]) = match self {
            Command::List => (tag::LIST, &[]),
            Command::BootSlot(slot) => (tag::BOOT, &[*slot]),
            Command::Select(slot) => (tag::SELECT, &[*slot]),
            Command::Boot => (tag::BOOT, &[]),
            Command::Erase(slot) => (tag::ERASE, &[*slot]),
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
                &[] => Ok(Command::Boot),
                &[slot] => Ok(Command::BootSlot(slot)),
                _ => Err(MessageError::BadLength),
            },
            tag::SELECT => match payload {
                &[slot] => Ok(Command::Select(slot)),
                _ => Err(MessageError::BadLength),
            },
            tag::ERASE => match payload {
                &[slot] => Ok(Command::Erase(slot)),
                _ => Err(MessageError::BadLength),
            },
            other => Err(MessageError::UnknownTag(other)),
        }
    }
}
