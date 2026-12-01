use boot_core::{CommandError, Instant, SlotError, SlotHeader, Slots};

pub mod led;
pub mod uart;

pub trait Indicator {
    fn show_selection(&mut self, slot: u8, info: &Result<SlotHeader, SlotError>, now: Instant);
    fn show_boot_pending(&mut self, slot: usize, info: &SlotHeader, now: Instant);
    fn _show_updating(&mut self, now: Instant); // once UART is implemented
    fn show_error(&mut self, now: Instant);
    fn tick(&mut self, now: Instant);
    fn show_scan(&mut self, _slots: &Slots);
    fn flush(&mut self);
    fn report_error(&mut self, error: &CommandError, now: Instant);
}

impl<A: Indicator, B: Indicator> Indicator for (A, B) {
    fn show_selection(&mut self, slot: u8, info: &Result<SlotHeader, SlotError>, now: Instant) {
        self.0.show_selection(slot, info, now);
        self.1.show_selection(slot, info, now);
    }
    fn show_boot_pending(&mut self, slot: usize, info: &SlotHeader, now: Instant) {
        self.0.show_boot_pending(slot, info, now);
        self.1.show_boot_pending(slot, info, now);
    }
    fn _show_updating(&mut self, now: Instant) {
        self.0._show_updating(now);
        self.1._show_updating(now);
    }
    fn show_error(&mut self, now: Instant) {
        self.0.show_error(now);
        self.1.show_error(now);
    }
    fn tick(&mut self, now: Instant) {
        self.0.tick(now);
        self.1.tick(now);
    }
    fn show_scan(&mut self, slots: &Slots) {
        self.0.show_scan(slots);
        self.1.show_scan(slots);
    }
    fn flush(&mut self) {
        self.0.flush();
        self.1.flush();
    }
    fn report_error(&mut self, error: &CommandError, now: Instant) {
        self.0.report_error(error, now);
        self.1.report_error(error, now);
    }
}
