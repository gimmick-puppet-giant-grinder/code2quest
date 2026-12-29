//! Game time. The world runs on game minutes: walking, resting and travel advance it.
//! Nothing waits on the real clock except the bounded offline catch-up (see `world`).

use crate::lang::{tr, trf};
use serde::{Deserialize, Serialize};

pub const MINUTES_PER_DAY: u64 = 24 * 60;
pub const DAYS_PER_SEASON: u64 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DayPhase {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl DayPhase {
    /// The part of the day as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            DayPhase::Dawn => tr("Dawn"),
            DayPhase::Day => tr("Day"),
            DayPhase::Dusk => tr("Dusk"),
            DayPhase::Night => tr("Night"),
        }
    }

    /// The id that conditions and the AI use.
    pub fn label(self) -> &'static str {
        match self {
            DayPhase::Dawn => "dawn",
            DayPhase::Day => "day",
            DayPhase::Dusk => "dusk",
            DayPhase::Night => "night",
        }
    }

    /// The part of the day a label names: "dawn", "day", "dusk" or "night".
    pub fn from_label(label: &str) -> Option<DayPhase> {
        [
            DayPhase::Dawn,
            DayPhase::Day,
            DayPhase::Dusk,
            DayPhase::Night,
        ]
        .into_iter()
        .find(|p| p.label() == label)
    }

    /// The hour it begins.
    pub fn start_hour(self) -> u64 {
        match self {
            DayPhase::Dawn => 5,
            DayPhase::Day => 7,
            DayPhase::Dusk => 18,
            DayPhase::Night => 20,
        }
    }
}

/// The days of the week and the seasons, in the language in use.
fn weekdays() -> [&'static str; 7] {
    [
        tr("Agnese"),
        tr("Berta"),
        tr("Clelia"),
        tr("Dina"),
        tr("Elma"),
        tr("Fosca"),
        tr("Gilda"),
    ]
}

fn seasons() -> [&'static str; 4] {
    [tr("Spring"), tr("Summer"), tr("Autumn"), tr("Winter")]
}

/// The seasons as a date says them, in one piece: Italian joins "di" to a vowel ("d'Estate").
fn of_seasons() -> [&'static str; 4] {
    [
        tr("of Spring"),
        tr("of Summer"),
        tr("of Autumn"),
        tr("of Winter"),
    ]
}

/// A day of the season as a date says it: "1st", "2nd", "11th".
fn ordinal(day: u64) -> String {
    let n = day.to_string();
    let n = [("day", n.as_str())];
    match day {
        // Apart from the others: Italian marks only the first.
        1 => tr("1st").to_string(),
        21 => trf("{day}st", &n),
        2 | 22 => trf("{day}nd", &n),
        3 | 23 => trf("{day}rd", &n),
        _ => trf("{day}th", &n),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GameTime(pub u64);

impl GameTime {
    pub fn day(self) -> u64 {
        self.0 / MINUTES_PER_DAY + 1
    }
    pub fn hour(self) -> u64 {
        (self.0 % MINUTES_PER_DAY) / 60
    }
    pub fn minute(self) -> u64 {
        self.0 % 60
    }
    /// Minutes since midnight.
    pub fn of_day(self) -> u64 {
        self.0 % MINUTES_PER_DAY
    }
    pub fn phase(self) -> DayPhase {
        match self.hour() {
            5..=6 => DayPhase::Dawn,
            7..=17 => DayPhase::Day,
            18..=19 => DayPhase::Dusk,
            _ => DayPhase::Night,
        }
    }
    pub fn weekday(self) -> &'static str {
        weekdays()[((self.day() - 1) % 7) as usize]
    }
    pub fn season(self) -> &'static str {
        seasons()[self.season_index()]
    }
    /// The season's place in the year, from the day alone.
    fn season_index(self) -> usize {
        (((self.day() - 1) / DAYS_PER_SEASON) % 4) as usize
    }
    pub fn advance(&mut self, minutes: u64) {
        self.0 += minutes;
    }
    /// Advance to the next given hour (e.g. 7 for "the next morning").
    pub fn advance_to_hour(&mut self, hour: u64) {
        let now = self.0 % MINUTES_PER_DAY;
        let target = hour * 60;
        let wait = if target > now {
            target - now
        } else {
            MINUTES_PER_DAY - now + target
        };
        self.0 += wait;
    }
    /// Let time pass until this hour of the same day, if it is still to come.
    pub fn pass_to_hour(&mut self, hour: u64) {
        if hour * 60 > self.0 % MINUTES_PER_DAY {
            self.advance_to_hour(hour);
        }
    }
    /// Let time pass until `phase` next begins: today if it is still to come, else tomorrow.
    pub fn wait_for(&mut self, phase: DayPhase) {
        self.advance_to_hour(phase.start_hour());
    }
    /// Dawn of the day `days` after this one, in minutes.
    pub fn dawn_after(self, days: u64) -> u64 {
        (self.0 / MINUTES_PER_DAY + days) * MINUTES_PER_DAY + DayPhase::Dawn.start_hour() * 60
    }
    /// Sleep through the night: the next day of the calendar, at `hour`:00.
    pub fn wake(&mut self, hour: u64) {
        self.0 = (self.0 / MINUTES_PER_DAY + 1) * MINUTES_PER_DAY + hour * 60;
    }
    /// How dark the world looks, 0 (noon) to 1 (midnight), in coarse steps.
    pub fn darkness(self) -> f32 {
        match self.phase() {
            DayPhase::Day => 0.0,
            DayPhase::Dawn => 0.25,
            DayPhase::Dusk => 0.3,
            DayPhase::Night => 0.55,
        }
    }
    pub fn clock(self) -> String {
        format!("{:02}:{:02}", self.hour(), self.minute())
    }
    pub fn long(self) -> String {
        trf(
            "{weekday}, day {day} {of_season}",
            &[
                ("weekday", self.weekday()),
                ("day", &((self.day() - 1) % DAYS_PER_SEASON + 1).to_string()),
                ("of_season", of_seasons()[self.season_index()]),
            ],
        )
    }

    /// The date for the side panel: "Agnese, 1st of Summer".
    pub fn short(self) -> String {
        trf(
            "{weekday}, {day} {of_season}",
            &[
                ("weekday", self.weekday()),
                ("day", &ordinal((self.day() - 1) % DAYS_PER_SEASON + 1)),
                ("of_season", of_seasons()[self.season_index()]),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_says_the_day_as_people_do() {
        let short = |day: u64| GameTime((day - 1) * MINUTES_PER_DAY).short();
        assert_eq!(short(DAYS_PER_SEASON + 1), "Agnese, 1st of Summer");
        let said: Vec<String> = (1..=DAYS_PER_SEASON).map(ordinal).collect();
        let expected = "1st 2nd 3rd 4th 5th 6th 7th 8th 9th 10th 11th 12th 13th 14th 15th 16th \
                        17th 18th 19th 20th 21st 22nd 23rd 24th 25th 26th 27th 28th";
        assert_eq!(said.join(" "), expected);
    }

    #[test]
    fn phases_and_calendar() {
        let t = GameTime(8 * 60);
        assert_eq!(t.day(), 1);
        assert_eq!(t.phase(), DayPhase::Day);
        assert_eq!(GameTime(22 * 60).phase(), DayPhase::Night);
        assert_eq!(GameTime(5 * 60).phase(), DayPhase::Dawn);
        assert_eq!(GameTime(MINUTES_PER_DAY * 7).weekday(), "Agnese");
        assert_eq!(GameTime(MINUTES_PER_DAY * 28).season(), "Summer");
    }

    #[test]
    fn advance_to_next_morning() {
        let mut t = GameTime(22 * 60);
        t.advance_to_hour(7);
        assert_eq!(t.day(), 2);
        assert_eq!(t.hour(), 7);
        let mut t = GameTime(6 * 60);
        t.advance_to_hour(7);
        assert_eq!((t.day(), t.hour()), (1, 7));
    }

    #[test]
    fn an_hour_of_the_same_day_never_goes_to_the_next() {
        let mut t = GameTime(10 * 60);
        t.pass_to_hour(15);
        assert_eq!((t.day(), t.clock().as_str()), (1, "15:00"));
        let mut t = GameTime(18 * 60 + 5);
        t.pass_to_hour(15);
        assert_eq!((t.day(), t.clock().as_str()), (1, "18:05"));
    }
}
