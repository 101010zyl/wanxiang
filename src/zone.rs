//! Convert between local clocks and instants using only the bundled IANA data.
use crate::{DateTime, Error, FixedOffset, NaiveDateTime, check_civil_year};
use chrono::{Datelike, Timelike};
use std::str::FromStr;

/// A zone in the embedded database. Parse an IANA identifier to select it.
#[derive(Clone, Copy, Debug)]
pub struct Tz(tz::TimeZoneRef<'static>);

impl FromStr for Tz {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Error> {
        tzdb::tz_by_name(name).map(Self).ok_or(Error::UnknownZone)
    }
}

impl Tz {
    /// Show a resolved instant in this zone, preserving the UTC second and
    /// fraction. During a fold the two occurrences have different offsets.
    /// The resulting local year must be in 1900–2052.
    pub fn at(self, instant: DateTime<FixedOffset>) -> Result<DateTime<FixedOffset>, Error> {
        let kind = self
            .0
            .find_local_time_type(instant.timestamp())
            .map_err(|_| Error::OutOfRange)?;
        let offset = FixedOffset::east_opt(kind.ut_offset()).ok_or(Error::OutOfRange)?;
        let local = instant.with_timezone(&offset);
        crate::solar::civil_time(local)?;
        Ok(local)
    }
}

/// Resolve local time using the embedded IANA database.
///
/// Returns an error for gaps, folds, leap seconds or unsupported local years.
/// To choose a side of a fold, pass an explicit offset to [`crate::four_pillars`].
///
/// ```
/// use wanxiang::resolve_local;
/// let birth = resolve_local("1990-07-01T12:00:00".parse()?, "Asia/Shanghai".parse()?)?;
/// assert_eq!(birth.offset().local_minus_utc(), 9 * 3600);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn resolve_local(local: NaiveDateTime, zone: Tz) -> Result<DateTime<FixedOffset>, Error> {
    check_civil_year(local.year())?;
    if local.nanosecond() >= 1_000_000_000 {
        return Err(Error::LeapSecond);
    }
    // Two candidates suffice to detect a fold. count() includes any overflow.
    let mut buf = [None; 2];
    let hits = tz::DateTime::find_n(
        &mut buf,
        local.year(),
        local.month() as u8,
        local.day() as u8,
        local.hour() as u8,
        local.minute() as u8,
        local.second() as u8,
        local.nanosecond(),
        zone.0,
    )
    .map_err(|_| Error::OutOfRange)?;
    if hits.count() > 1 {
        return Err(Error::AmbiguousTime);
    }
    let instant = hits.unique().ok_or(Error::NonexistentTime)?;
    let offset =
        FixedOffset::east_opt(instant.local_time_type().ut_offset()).ok_or(Error::OutOfRange)?;
    local
        .and_local_timezone(offset)
        .single()
        .ok_or(Error::OutOfRange)
}
