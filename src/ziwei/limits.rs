//! Palace age labels for the life-palace-first convention.
use super::{Chart, Palace};
use crate::{
    Branch,
    luck::{Direction, Sex},
};

/// Nominal ages in one palace. Age one is the first year of life.
/// The labels alone do not determine a calendar switch date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ages {
    /// First nominal age in the palace's ten-year interval (大限).
    pub decade_start: u8,
    /// Last age in the interval, inclusive.
    pub decade_end: u8,
    /// First nominal age in the annual cycle (小限), recurring every twelve.
    pub minor_start: u8,
}

/// One pass of twelve decades and the repeating twelve-year minor cycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    chart: Chart,
    sex: Sex,
}

impl Chart {
    /// Start the first decade in Life at the bureau number. The lunar
    /// year, hour and counted month come from this chart.
    pub const fn limits(self, sex: Sex) -> Limits {
        Limits { chart: self, sex }
    }
}

fn steps(from: Branch, to: Branch, direction: Direction) -> u8 {
    let forward = (to.index() + 12 - from.index()) % 12;
    match direction {
        Direction::Forward => forward,
        Direction::Reverse => (12 - forward) % 12,
    }
}

impl Limits {
    /// Forward advances branches from Life to Parents. Reverse reaches
    /// Siblings next. Use the lunar year's stem, including before Lichun.
    pub const fn decade_direction(self) -> Direction {
        Direction::from_year(self.chart.lunar_year().stem(), self.sex)
    }

    /// Annual direction uses only the stated category.
    pub const fn minor_direction(self) -> Direction {
        match self.sex {
            Sex::Male => Direction::Forward,
            Sex::Female => Direction::Reverse,
        }
    }

    /// Read both schedules at the given natal palace.
    pub fn ages(self, palace: Palace) -> Ages {
        use Branch::*;
        let life = self.chart.palace(Palace::Life).branch();
        let first = match self.chart.lunar_year().branch() {
            Yin | Wu | Xu => Chen,
            Shen | Zi | Chen => Xu,
            Si | You | Chou => Wei,
            Hai | Mao | Wei => Chou,
        };
        let target = self.chart.palace(palace).branch();
        let decade_start =
            self.chart.bureau().number() + 10 * steps(life, target, self.decade_direction());
        Ages {
            decade_start,
            decade_end: decade_start + 9,
            minor_start: 1 + steps(first, target, self.minor_direction()),
        }
    }
}
