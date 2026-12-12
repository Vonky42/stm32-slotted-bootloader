//! Tetst for `protocol::Event`.
//!
//! Every Event is encoded, uart framed, deframed, and decoded again. It should come
//! back as the same Event.
//!
//! Add new Events to `events()` and `_events_covered()`.

use boot_core::*;

#[test]
/// Tests whether protocol.rs correctly encodes and decodes all Events
fn events_enc_dec() {
    let mut failures = Vec::new();
    for event in events() {
        match event_enc_dec(&event) {
            Ok(back) if back == event => {} // correct
            Ok(back) => failures.push(format!("{event:?} resulted in {back:?}")), // incorrect transmission
            Err(err) => failures.push(format!("{event:?} caused error {err:?}")), // failed transmission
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

/// Encode and decode an Event (protocol round-trip)
fn event_enc_dec(event: &Event) -> Result<Event, String> {
    let mut frame_buf = [0u8; MAX_FRAME];
    let len = event.encode(&mut frame_buf);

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
    Event::decode(tag, payload).map_err(|e| format!("decode tag {tag:#04x}: {e:?}"))
}

/// All currently implemented Events (boot-core/protocol/event.rs)
fn events() -> Vec<Event> {
    let mut events = vec![
        Event::Written { total: 256 },
        Event::Erased(0),
        Event::BootPending(header()),
        Event::Selected(header()),
    ];
    events.extend(slots_mix().into_iter().map(Event::Slots));
    events.extend(command_errors().into_iter().map(Event::Error));
    events.extend(slot_results().into_iter().map(Event::Updated));
    events
}

// Compile time check/reminder that all `Event`s are being tested
fn _events_covered(e: &Event) {
    match e {
        Event::Slots(_)
        | Event::BootPending(_)
        | Event::Selected(_)
        | Event::Error(_)
        | Event::Erased(_)
        | Event::Written { .. }
        | Event::Updated(_) => {}
    }
}

/// Dummy header
fn header() -> SlotHeader {
    let mut h = SlotHeader::unpatched(0, "blinky", pack_version("0", "1", "42"));
    h.image_size = 420;
    h.image_crc = 0x42;
    h.header_crc = 0x27;
    h
}

/// Dummy SlotErrors
fn slot_errors() -> Vec<SlotError> {
    vec![
        SlotError::Empty,
        SlotError::BadMagic(0x1234_5678),
        SlotError::BadHeaderCrc {
            stored: 1,
            computed: 2,
        },
        SlotError::WrongSlot {
            built_for: 2,
            found_in: 3,
        },
        SlotError::BadSize(0x0002_0000),
        SlotError::BadImageCrc {
            stored: 3,
            computed: 4,
        },
        SlotError::BadVectors {
            msp: 0x2002_0000,
            rv: 0x0804_0201,
        },
    ]
}

/// Dummy Result<SlotHeader, SlotError>
fn slot_results() -> Vec<Result<SlotHeader, SlotError>> {
    let mut slot_results = vec![Ok(header())];
    slot_results.extend(slot_errors().into_iter().map(Err));
    slot_results
}

/// Dummy Slots (scan result)
fn slots_mix() -> Vec<Slots> {
    vec![
        [
            Ok(header()),
            Err(SlotError::Empty),
            Ok(header()),
            Err(SlotError::WrongSlot {
                built_for: 2,
                found_in: 3,
            }),
        ],
        [Err(SlotError::Empty); 4],
        [Ok(header()), Ok(header()), Ok(header()), Ok(header())],
    ]
}

/// Dummy CommandErrors
fn command_errors() -> Vec<CommandError> {
    let mut command_errors: Vec<CommandError> = slot_errors()
        .into_iter()
        .map(|err| CommandError::InvalidSlot {
            index: 1,
            error: err,
        })
        .collect();
    command_errors.extend([
        CommandError::NoValidSlot,
        CommandError::NoSuchSlot(255),
        CommandError::Flash,
        CommandError::Timeout,
        CommandError::BadSize(8),
    ]);
    command_errors
}
