use selixyyap_core::clock::{self, DateFormat};

use crate::{Clock, Prefs};

impl Prefs {
    pub fn settle_clock(&mut self) {
        if self.hour_cycle.is_none() {
            return;
        }
        self.twelve_hour_clock = match self.hour_cycle_code() {
            1 => true,
            2 => false,
            _ => self.language().locale().dates == DateFormat::MonthDayYear,
        };
    }

    pub fn apply_clock(&self) {
        clock::set_date_format(
            self.date_format
                .and_then(|index| DateFormat::ALL.get(usize::try_from(index).ok()?).copied()),
        );
        clock::set_twelve_hour_clock(self.twelve_hour_clock);
    }

    pub fn hour_cycle_code(&self) -> u8 {
        match self.hour_cycle {
            Some(cycle) => cycle.clamp(0, 2) as u8,
            None if self.twelve_hour_clock => 1,
            None => 2,
        }
    }

    pub fn set_hour_cycle(&mut self, code: u8) {
        self.hour_cycle = Some(i32::from(code.min(2)));
        self.settle_clock();
    }

    pub fn clock(&self) -> Clock {
        Clock {
            twelve_hour: self.twelve_hour_clock,
            seconds: self.clock_seconds,
        }
    }
}
