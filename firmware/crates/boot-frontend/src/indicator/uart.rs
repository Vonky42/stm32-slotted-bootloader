use super::Indicator;
use boot_core::{Event, Instant, MAX_FRAME, SlotError, SlotHeader};
use embedded_hal_nb::nb;

pub struct UartIndicator<W> {
    tx: W,
}

impl<W: embedded_hal_nb::serial::Write<u8>> UartIndicator<W> {
    pub fn new(tx: W) -> Self {
        Self { tx }
    }

    /// Send an Event over UART
    fn send(&mut self, event: Event) {
        debug!("sending: {}", &event);
        let mut buf = [0u8; MAX_FRAME];
        let n = event.encode(&mut buf);
        for &byte in &buf[..n] {
            let _ = nb::block!(self.tx.write(byte));
        }
    }
}

impl<W: embedded_hal_nb::serial::Write<u8>> Indicator for UartIndicator<W> {
    // TODO: encode slot information
    fn show_selection(&mut self, slot: u8, _info: &Result<SlotHeader, SlotError>, _now: Instant) {
        self.send(Event::Selected(slot));
    }
    fn show_boot_pending(&mut self, slot: usize, _now: Instant) {
        self.send(Event::Selected(slot as u8));
    }
    fn _show_updating(&mut self, _now: Instant) {}
    fn show_error(&mut self, _now: Instant) {}
    fn tick(&mut self, _now: Instant) {}
    fn show_scan(&mut self, slots: &boot_core::Slots) {
        self.send(Event::Slots(*slots))
    }
    fn flush(&mut self) {
        let _ = nb::block!(self.tx.flush());
    }
}
