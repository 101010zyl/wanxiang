//! Modern Chinese lunisolar dates on the fixed +08 calendar meridian.
//!
//! These are dates, independent of location, birth clock and pillar rules.
//! Historical dates follow the modern rules projected backward.
//!
//! ```
//! use wanxiang::{NaiveDate, lunisolar::{LunarDate, MonthKind, leap_month}};
//! let date: NaiveDate = "2033-12-22".parse()?;
//! let lunar = LunarDate::from_gregorian(date)?;
//! assert_eq!(lunar, LunarDate::new(2033, 11, MonthKind::Leap, 1)?);
//! assert_eq!(leap_month(2033)?, Some(11));
//! assert_eq!(lunar.to_gregorian(), date);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
mod data;

use crate::{NaiveDate, TimeDelta};
use data::{STARTS, YEARS};
use std::fmt;

const FIRST: NaiveDate = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
const LAST: NaiveDate = NaiveDate::from_ymd_opt(2052, 12, 31).unwrap();
const FIRST_LUNAR_YEAR: i32 = 1899;

/// A leap month repeats the number of the preceding regular month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonthKind {
    /// The ordinary occurrence of this month number.
    Regular,
    /// The additional occurrence of this month number.
    Leap,
}

/// How to count months for a chart based on a leap date. This does
/// not change the calendar date or convert it to another month.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeapMonth {
    /// Count the repeated month by its own number.
    Repeat,
    /// Count the repeated month as the following month.
    Following,
}

/// Invalid labels and limits of the Gregorian conversion interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarError {
    /// The date or month lies outside 1900-01-01 through 2052-12-31.
    OutOfRange,
    /// An annual query requires the entire lunar year.
    IncompleteYear,
    /// Month numbers run from 1 through 12.
    InvalidMonth,
    /// The requested month number does not repeat in this year.
    NoLeapMonth,
    /// The day is zero or exceeds the actual length of the month.
    InvalidDay,
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutOfRange => "date outside 1900-01-01 through 2052-12-31",
            Self::IncompleteYear => "the calendar covers only part of this lunar year",
            Self::InvalidMonth => "expected a lunar month from 1 through 12",
            Self::NoLeapMonth => "this lunar month has no leap occurrence",
            Self::InvalidDay => "day outside the lunar month",
        })
    }
}

impl std::error::Error for CalendarError {}

fn year_index(year: i32) -> Result<usize, CalendarError> {
    if !(FIRST_LUNAR_YEAR..=2052).contains(&year) {
        return Err(CalendarError::OutOfRange);
    }
    Ok((year - FIRST_LUNAR_YEAR) as usize)
}

/// Repeated month number, or None for an ordinary year. Only 1900–2051
/// are complete lunar years. The two partial years return IncompleteYear.
pub fn leap_month(year: i32) -> Result<Option<u8>, CalendarError> {
    let i = year_index(year)?;
    if i == 0 || i + 1 == YEARS.len() {
        return Err(CalendarError::IncompleteYear);
    }
    let leap = YEARS[i].2;
    Ok((leap != 0).then_some(leap))
}

fn month_index(year: i32, month: u8, kind: MonthKind) -> Result<usize, CalendarError> {
    let i = year_index(year)?;
    let (start, first, leap) = YEARS[i];
    if !(1..=12).contains(&month) {
        return Err(CalendarError::InvalidMonth);
    }
    if month < first {
        return Err(CalendarError::OutOfRange);
    }
    if kind == MonthKind::Leap && month != leap {
        return Err(CalendarError::NoLeapMonth);
    }
    let extra = leap != 0 && (month > leap || kind == MonthKind::Leap);
    let index = usize::from(start) + usize::from(month - first) + usize::from(extra);
    if index >= STARTS.len() - 1 {
        return Err(CalendarError::OutOfRange);
    }
    Ok(index)
}

fn length(index: usize) -> u8 {
    (STARTS[index + 1] - STARTS[index]) as u8
}

/// Actual length of an intersecting lunar month, even when the supported
/// interval ends partway through it. Day 12 of month 11 in 2052 is outside
/// the interval although the month has 30 days.
pub fn days_in_month(year: i32, month: u8, kind: MonthKind) -> Result<u8, CalendarError> {
    month_index(year, month, kind).map(length)
}

/// A valid, reversible calendar date. Dates are ordered chronologically.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LunarDate {
    index: u16,
    day: u8,
}

impl LunarDate {
    /// Return a chart month from 1 through 12. Following counts a leap
    /// month as the next number, wrapping from 12 to 1 if necessary.
    /// The year and day remain those of this date.
    pub fn counted_month(self, rule: LeapMonth) -> u8 {
        if self.is_leap() && rule == LeapMonth::Following {
            self.month() % 12 + 1
        } else {
            self.month()
        }
    }

    /// Construct a lunar date. Month and day are one-based. In 1899 only
    /// month 12 is supported. In 2052 the last supported day is 11/11.
    pub fn new(year: i32, month: u8, kind: MonthKind, day: u8) -> Result<Self, CalendarError> {
        let index = month_index(year, month, kind)?;
        if day == 0 || day > length(index) {
            return Err(CalendarError::InvalidDay);
        }
        let date = Self {
            index: index as u16,
            day,
        };
        if i64::from(date.offset()) > (LAST - FIRST).num_days() {
            return Err(CalendarError::OutOfRange);
        }
        Ok(date)
    }

    /// Convert a Gregorian calendar date in 1900–2052 inclusive.
    pub fn from_gregorian(date: NaiveDate) -> Result<Self, CalendarError> {
        if !(FIRST..=LAST).contains(&date) {
            return Err(CalendarError::OutOfRange);
        }
        let offset = (date - FIRST).num_days() as u16;
        // STARTS begins at zero and ends with an exclusive sentinel.
        let i = STARTS.partition_point(|&start| start <= offset) - 1;
        Ok(Self {
            index: i as u16,
            day: (offset - STARTS[i] + 1) as u8,
        })
    }

    fn offset(self) -> u16 {
        STARTS[self.index as usize] + u16::from(self.day) - 1
    }

    /// Return the corresponding Gregorian calendar date.
    pub fn to_gregorian(self) -> NaiveDate {
        FIRST + TimeDelta::days(self.offset().into())
    }

    #[inline]
    fn year_index(self) -> usize {
        YEARS.partition_point(|&(start, _, _)| start <= self.index) - 1
    }

    /// Gregorian year in which the first regular lunar month began.
    #[inline]
    pub fn year(self) -> i32 {
        FIRST_LUNAR_YEAR + self.year_index() as i32
    }

    /// Traditional month number from 1 to 12, shared by a leap month and its predecessor.
    #[inline]
    pub fn month(self) -> u8 {
        let (start, first, leap) = YEARS[self.year_index()];
        let ordinal = first + (self.index - start) as u8;
        ordinal - u8::from(leap != 0 && ordinal > leap)
    }

    /// Whether this is the repeated occurrence of the month.
    #[inline]
    pub fn is_leap(self) -> bool {
        let (start, first, leap) = YEARS[self.year_index()];
        leap != 0 && first + (self.index - start) as u8 == leap + 1
    }

    /// The occurrence to pass to [days_in_month] or [Self::new].
    #[inline]
    pub fn month_kind(self) -> MonthKind {
        if self.is_leap() {
            MonthKind::Leap
        } else {
            MonthKind::Regular
        }
    }

    /// One-based day within the lunar month.
    pub fn day(self) -> u8 {
        self.day
    }
}

impl fmt::Debug for LunarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LunarDate")
            .field("year", &self.year())
            .field("month", &self.month())
            .field("leap", &self.is_leap())
            .field("day", &self.day)
            .finish()
    }
}
