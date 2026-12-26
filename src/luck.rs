//! Ten-year periods (大运) with an explicit direction and fixed-offset projection.
//!
//! ```
//! use wanxiang::{DateTime, year_month, luck::{Cycle, Direction, Sex}};
//! let birth = DateTime::parse_from_rfc3339("2024-01-30T02:27:08Z")?;
//! let direction = Direction::from_year(year_month(birth)?.0.stem(), Sex::Female);
//! let cycle = Cycle::new(birth, direction)?;
//! assert_eq!(cycle.start_age().months, 9); // 1 year and 9 months
//! assert_eq!(cycle.period(0).pillar.to_string(), "丙寅");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{
    DateTime, Error, FixedOffset, GanZhi, SolarTerm, Stem, TimeDelta, YinYang, solar, solar_period,
    terms,
};
use chrono::{Datelike, Months};

/// Traditional category used by the direction rules in BaZi and Zi Wei.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sex {
    /// 男
    Male,
    /// 女
    Female,
}

/// Direction around a cycle. BaZi starts next to the birth month.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Advance in cycle order. In BaZi, count to the next jie.
    Forward,
    /// Retreat in cycle order. In BaZi, count from the opening jie.
    Reverse,
}

impl Direction {
    /// Apply 阳男阴女顺、阴男阳女逆 to the supplied year stem. Use the solar
    /// year pillar for BaZi and the lunar year for Zi Wei.
    pub const fn from_year(stem: Stem, sex: Sex) -> Self {
        match (stem.yin_yang(), sex) {
            (YinYang::Yang, Sex::Male) | (YinYang::Yin, Sex::Female) => Self::Forward,
            _ => Self::Reverse,
        }
    }
}

/// Nominal starting age (起运). Three days of the term gap equal one year.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StartAge {
    /// Whole years of twelve nominal months.
    pub years: u8,
    /// Remaining months of thirty nominal days, 0 to 11.
    pub months: u8,
    /// Remaining whole days, 0 to 29.
    pub days: u8,
    /// Nonnegative remainder below one day.
    pub subday: TimeDelta,
}

/// One ten-year period. It ends when the next one starts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Period {
    /// The stem and branch assigned to this period.
    pub pillar: GanZhi,
    /// Inclusive start projected at the original fixed offset.
    pub start: DateTime<FixedOffset>,
}

/// A birth, its monthly pillar and the jie chosen for counting.
#[derive(Clone, Copy, Debug)]
pub struct Cycle {
    birth: DateTime<FixedOffset>,
    month: GanZhi,
    direction: Direction,
    jie: SolarTerm,
}

impl Cycle {
    /// Use the original resolved timestamp, before applying any solar
    /// correction. Reverse includes a jie exactly at birth. Forward
    /// always selects a strictly later jie. Rejects leap seconds and
    /// local birth years outside 1900–2052.
    pub fn new(birth: DateTime<FixedOffset>, direction: Direction) -> Result<Self, Error> {
        let year = solar::civil_time(birth)?.year();
        let (_, month, count) = solar_period(birth, year)?;
        // Number of month openings at or before birth across all table years.
        let elapsed = (year - terms::FIRST_YEAR) as usize * 12 + count;
        let jie = match direction {
            Direction::Reverse if elapsed == 0 => SolarTerm {
                longitude: 255,
                unix_seconds: terms::PREVIOUS_JIE,
            },
            Direction::Forward if elapsed == terms::TERMS.len() * 12 => SolarTerm {
                longitude: 285,
                unix_seconds: terms::NEXT_JIE,
            },
            _ => {
                let i = elapsed - usize::from(direction == Direction::Reverse);
                SolarTerm {
                    longitude: ((285 + 30 * (i % 12)) % 360) as u16,
                    unix_seconds: terms::TERMS[i / 12][2 * (i % 12)],
                }
            }
        };
        Ok(Self {
            birth,
            month,
            direction,
            jie,
        })
    }

    /// The actual table entry used for the gap, including adjacent
    /// Daxue 1899 or Xiaohan 2053 when needed.
    pub const fn jie(self) -> SolarTerm {
        self.jie
    }

    /// Scale the absolute gap by 120 before dividing it into age units.
    /// The full nanosecond remainder is retained. The jie is stored to
    /// whole seconds and its physical timing has additional uncertainty.
    pub fn start_age(self) -> StartAge {
        let gap = TimeDelta::seconds(self.jie.unix_seconds - self.birth.timestamp())
            - TimeDelta::nanoseconds(self.birth.timestamp_subsec_nanos().into());
        let age = gap.abs() * 120;
        let days = age.num_days();
        StartAge {
            years: (days / 360) as u8,
            months: (days / 30 % 12) as u8,
            days: (days % 30) as u8,
            subday: age - TimeDelta::days(days),
        }
    }

    /// Project a zero-based decade directly from birth. Add all calendar
    /// months together, clamping the original day to the last valid day,
    /// then add the remaining duration. No later DST changes are applied.
    /// Projected dates may fall outside the solar term table.
    pub fn period(self, index: u8) -> Period {
        let age = self.start_age();
        let months = 120 * u32::from(index) + 12 * u32::from(age.years) + u32::from(age.months);
        // Even index 255 and the maximum start age stay below year 4615.
        // FixedOffset has neither gaps nor folds.
        let start =
            self.birth + Months::new(months) + TimeDelta::days(age.days.into()) + age.subday;
        let step = i32::from(index) + 1;
        let pillar = self.month.offset(match self.direction {
            Direction::Forward => step,
            Direction::Reverse => -step,
        });
        Period { pillar, start }
    }
}
