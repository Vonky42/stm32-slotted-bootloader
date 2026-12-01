use super::Indicator;
use boot_core::{CommandError, Event, Instant, MAX_FRAME, SlotError, SlotHeader, Slots};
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
    // TODO: MAKE info: &SlotHeader
    fn show_selection(&mut self, _slot: u8, info: &Result<SlotHeader, SlotError>, _now: Instant) {
        self.send(Event::Selected(*info));
    }
    fn show_boot_pending(&mut self, _slot: usize, info: &SlotHeader, _now: Instant) {
        self.send(Event::BootPending(*info));
    }
    fn _show_updating(&mut self, _now: Instant) {}
    fn show_error(&mut self, _now: Instant) {}
    fn tick(&mut self, _now: Instant) {}
    fn show_scan(&mut self, slots: &Slots) {
        self.send(Event::Slots(*slots))
    }
    fn flush(&mut self) {
        let _ = nb::block!(self.tx.flush());
    }
    fn report_error(&mut self, error: &CommandError, _now: Instant) {
        self.send(Event::Error(*error));
    }
}
