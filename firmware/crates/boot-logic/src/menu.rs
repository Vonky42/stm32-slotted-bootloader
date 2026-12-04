use crate::input::MenuInput;
use boot_core::{Command, CommandError, Duration, Instant, SLOTS, Slot, Slots};

use crate::indicator::Indicator;

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
enum MenuState {
    NoValidSlot,
    Selecting(usize),
    Armed(usize),
}

pub struct BootMenu {
    state: MenuState,
    slots: Slots,
    timeout: Option<Duration>,
    last_activity: Instant,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MenuCommand {
    Next,
    Arm,
    Boot,
    List,
    BootSlot(usize),
    SelectSlot(usize),
    Erase(usize),
    Write { slot: usize, size: u32 },
}

impl MenuCommand {
    // Command has the same meaning regardless of menu state
    fn is_stateless(&self) -> bool {
        match self {
            MenuCommand::List
            | MenuCommand::SelectSlot(_)
            | MenuCommand::BootSlot(_)
            | MenuCommand::Erase(_)
            | MenuCommand::Write { slot: _, size: _ } => true,
            MenuCommand::Next | MenuCommand::Arm | MenuCommand::Boot => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Action {
    Boot(usize),
    Flash(FlashOperation),
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FlashOperation {
    Erase { slot: Slot },
    Flash { slot: Slot, size: u32 },
}

impl BootMenu {
    pub fn new(slots: Slots, now: Instant, timeout: Option<Duration>) -> Self {
        let first_valid = slots.iter().position(|s| s.is_ok());
        let initial_state = first_valid.map_or(MenuState::NoValidSlot, |selected| {
            MenuState::Selecting(selected)
        });

        if initial_state == MenuState::NoValidSlot {
            debug!("No valid slot?!");
        }

        let menu = Self {
            state: initial_state,
            slots: slots,
            timeout,
            last_activity: now,
        };
        menu
    }

    /// Forward the boot menu's state to the implemented indicator(s)
    pub fn show(&self, indicator: &mut impl Indicator, now: Instant) {
        match self.state {
            MenuState::Selecting(slot_index) => indicator.show_selection(
                slot_index as u8,
                &self.slots[slot_index].ok().unwrap(),
                now,
            ),
            MenuState::Armed(slot_index) => {
                indicator.show_boot_pending(slot_index, &self.slots[slot_index].ok().unwrap(), now)
            }
            MenuState::NoValidSlot => indicator.show_error(now),
        }
    }

    /// Change the bootloader's MenuState based on `event` ButtenEvent input
    pub fn handle(
        &mut self,
        cmd: MenuCommand,
        indicator: &mut impl Indicator,
        now: Instant,
    ) -> Option<Action> {
        self.last_activity = now;
        debug!("[BootMenu/handle]: hadling {}", cmd);

        let action = if cmd.is_stateless() {
            // Same meaning in every state
            match cmd {
                MenuCommand::List => {
                    indicator.show_scan(&self.slots);
                    None
                }
                // Boot slot or return InvalidSlot CommandError
                MenuCommand::BootSlot(slot) => match self.slots.get(slot) {
                    Some(Ok(slot)) => {
                        let index = slot.slot_number as usize;
                        indicator.show_boot_pending(index, slot, now);
                        Some(Action::Boot(index))
                    }
                    Some(Err(slot_error)) => {
                        indicator.report_error(
                            &CommandError::InvalidSlot {
                                index: slot as u8,
                                error: *slot_error,
                            },
                            now,
                        );
                        None
                    }
                    None => {
                        unreachable!(
                            "this slot doesn't exist, but also should not be able to be selected by design?!"
                        )
                    }
                },
                // Select slot or return InvalidSlot CommandError
                MenuCommand::SelectSlot(slot) => match self.slots.get(slot) {
                    Some(Ok(_)) => {
                        debug!("slot selected now: {}", slot);
                        self.state = MenuState::Selecting(slot);
                        None
                    }

                    Some(Err(slot_error)) => {
                        indicator.report_error(
                            &CommandError::InvalidSlot {
                                index: slot as u8,
                                error: *slot_error,
                            },
                            now,
                        );
                        None
                    }
                    None => {
                        unreachable!(
                            "this slot doesn't exist, but also should not be able to be selected by design?!"
                        )
                    }
                },
                MenuCommand::Erase(slot) => match SLOTS.get(slot) {
                    Some(&slot) => Some(Action::Flash(FlashOperation::Erase { slot })),
                    None => {
                        indicator.report_error(&CommandError::NoSuchSlot(slot as u8), now);
                        None
                    }
                },
                MenuCommand::Write { slot, size } => {
                    debug!("???");
                    match SLOTS.get(slot) {
                        // TODO: return to stop unsollicted "Selected"?
                        Some(&slot) => {
                            return Some(Action::Flash(FlashOperation::Flash { slot, size }));
                        }
                        None => {
                            indicator.report_error(&CommandError::NoSuchSlot(slot as u8), now);
                            None
                        }
                    }
                }
                _ => None,
            }
        } else {
            // Depend on current state
            match (self.state, cmd) {
                (MenuState::NoValidSlot, MenuCommand::Boot) => {
                    indicator.report_error(&CommandError::NoValidSlot, now);
                    None
                }
                (MenuState::NoValidSlot, _) => None,
                (MenuState::Selecting(s), MenuCommand::Arm) => {
                    debug!("boot pending on slot {}...", s);
                    self.state = MenuState::Armed(s);
                    None
                }
                // This is from direct boot, it does not wait for a Boot after the Arm
                (MenuState::Selecting(s), MenuCommand::Boot) => {
                    self.state = MenuState::Armed(s);
                    Some(Action::Boot(s))
                }
                (MenuState::Armed(s), MenuCommand::Boot) => Some(Action::Boot(s)),
                (MenuState::Selecting(_), MenuCommand::Next) => {
                    self.select_next();
                    None
                }
                _ => None,
            }
        };

        // TODO: change it so Selected is only emitted when selection actually changes
        self.show(indicator, now);

        action
    }

    /// Run the bootloaders main (menu) loop
    pub fn run(
        &mut self,
        input: &mut impl MenuInput,
        indicator: &mut impl Indicator,
        clock: impl Fn() -> Instant,
    ) -> Action {
        // let mut menu = Self::new(slots, clock(), timeout);
        loop {
            let now = clock();
            if let Some(action) = input
                .poll(now)
                .and_then(|cmd| self.handle(cmd, indicator, now))
                .or_else(|| self.tick(now))
            {
                return action;
            }

            indicator.tick(now);
        }
    }

    /// Handle time-based menu logic such as the `timeout` if configured
    pub fn tick(&mut self, now: Instant) -> Option<Action> {
        let timeout = self.timeout?;
        if now - self.last_activity < timeout {
            return None;
        }
        match self.state {
            MenuState::Selecting(s) => {
                debug!(
                    "boot menu timeout reached. booting selected slot {}",
                    &self.selected().unwrap()
                );
                Some(Action::Boot(s))
            }
            _ => None,
        }
    }

    /// Select the next valid slot
    fn select_next(&mut self) {
        let next_valid = self.next_valid();
        if let (MenuState::Selecting(s), Some(n)) = (&mut self.state, next_valid) {
            *s = n;
        };
        debug!("selected is now: {}", &self.selected().unwrap());
    }

    /// Returns the next valid slot index, or None
    fn next_valid(&self) -> Option<usize> {
        let current = self.selected()?;
        (1..=self.slots.len())
            .map(|i| (current + i) % self.slots.len())
            .find(|&s| self.slots[s].is_ok())
    }

    /// Returns the selected slot, unwarpping it from the current MenuState
    fn selected(&self) -> Option<usize> {
        match self.state {
            MenuState::Selecting(s) | MenuState::Armed(s) => Some(s),
            MenuState::NoValidSlot => None,
        }
    }
}

impl TryFrom<Command<'_>> for MenuCommand {
    type Error = ();

    fn try_from(cmd: Command) -> Result<Self, ()> {
        match cmd {
            Command::List => Ok(MenuCommand::List),
            Command::BootSlot(slot) => Ok(MenuCommand::BootSlot(slot as usize)),
            Command::Select(slot) => Ok(MenuCommand::SelectSlot(slot as usize)),
            Command::Boot => Ok(MenuCommand::Boot),
            Command::Erase(slot) => Ok(MenuCommand::Erase(slot as usize)),
            Command::Write { slot, size } => Ok(MenuCommand::Write {
                slot: slot as usize,
                size,
            }),
            // commands that are not valid when inside the menu: ignore
            Command::Data(_) => Err(()),
        }
    }
}
