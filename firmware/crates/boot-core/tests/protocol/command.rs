//! Tetst for `protocol::Command`.
//!
//! Every Command is encoded, uart framed, deframed, and decoded again. It should come
//! back as the same Event.
//!
//! Add new Events to `commands()` and `_commands_covered()`.

use boot_core::*;

#[test]
/// Tests whether protocol.rs correctly encodes and decodes all Commands
fn commands_enc_dec() {
    let mut failures = Vec::new();
    let dummy_data: Vec<u8> = (0..MAX_PAYLOAD).map(|i| i as u8).collect();
    for command in commands(&dummy_data) {
        if let Err(err) = command_enc_dec(&command) {
            failures.push(err);
        }
    }

    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// += Helpers =+

/// Encode and decode a Command (protocol round-trip)
fn command_enc_dec(command: &Command) -> Result<(), String> {
    let mut frame_buf = [0u8; MAX_FRAME];
    let len = command.encode(&mut frame_buf);

    let mut reader = FrameReader::new();
    let mut frame = None;
    for &byte in &frame_buf[..len] {
        if let Some(f) = reader.push(byte) {
            frame = Some(f.to_vec());
        }
    }
    let frame = frame.expect("no complete frame");

    let mut raw = [0u8; MAX_RAW];
    let (tag, payload) = decode_frame(&frame, &mut raw).map_err(|e| format!("frame: {e:?}"))?;
    match Command::decode(tag, payload).map_err(|e| format!("decode tag {tag:#04x}: {e:?}")) {
        Ok(back) if &back == command => Ok(()),
        Ok(back) => Err(format!("{command:?} resulted in {back:?}")),
        Err(err) => Err(format!("{command:?} caused error {err:?}")),
    }
}

fn commands(data: &[u8]) -> Vec<Command<'_>> {
    vec![
        Command::List,
        Command::BootSlot(1),
        Command::Select(2),
        Command::Boot,
        Command::Erase(2),
        Command::Write {
            slot: 0,
            size: 0x42067,
        },
        Command::Data(&data[..1]),
        Command::Data(&data[42..167]),
        Command::Data(&data[..MAX_PAYLOAD]),
    ]
}

// Compile time check/reminder that all `Command`s are being tested
fn _commands_covered(command: &Command) {
    match command {
        Command::List
        | Command::Boot
        | Command::BootSlot(_)
        | Command::Select(_)
        | Command::Erase(_)
        | Command::Write { .. }
        | Command::Data(_) => {}
    }
}
