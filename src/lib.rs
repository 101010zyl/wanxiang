//! Four Pillars on civil, mean or apparent clocks, [lunisolar] dates, [ziwei] charts and [yi] figures.
//!
//! ```
//! use wanxiang::{DateTime, DayBoundary, four_pillars};
//!
//! let birth = DateTime::parse_from_rfc3339("2019-01-27T23:30:00+08:00")?;
//! let chart = four_pillars(birth, DayBoundary::SplitZi)?;
//! assert_eq!(chart.day.index(), 0);
//! assert_eq!(chart.hour.to_string(), "丙子");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! For a named zone, enable `iana` and use `resolve_local`. No host clock
//! or default time zone is consulted. See the repository for time scales.

#[cfg(feature = "astro")]
pub mod astro;
mod eot;
mod ganzhi;
#[cfg(feature = "astro")]
pub mod indian;
mod interactions;
pub mod luck;
pub mod lunisolar;
mod nayin;
mod relations;
#[cfg(feature = "astro")]
pub mod sensitivity;
mod solar;
mod terms;
#[cfg(feature = "astro")]
pub mod western;
pub mod yi;
pub mod ziwei;

pub use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeDelta};
use chrono::{Datelike, Timelike};
pub use solar::{Clock, Longitude, clock_time, equation_of_time};
#[cfg(feature = "iana")]
mod zone;
pub use ganzhi::{Branch, GanZhi, Stem, Xun};
pub use interactions::{Interaction, PillarPosition, PunishmentRule};
pub use nayin::NaYin;
pub use relations::{
    EarthGrowth, Element, ElementRelation, GrowthStage, HiddenStems, TenGod, YinYang,
};
use terms::{FIRST_YEAR, TERMS};
#[cfg(feature = "iana")]
pub use tzdb::VERSION as IANA_TZDB_VERSION;
#[cfg(feature = "iana")]
pub use zone::{Tz, resolve_local};

/// Policy for the first half of the Zi hour, from 23:00 to midnight.
///
/// All three policies agree at other times. Choose explicitly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DayBoundary {
    /// Use the selected date for both the day and the hour stem.
    Midnight,
    /// Advance both the day and the hour stem basis at 23:00.
    ZiStart,
    /// Keep the selected day, deriving the hour stem from the following day.
    SplitZi,
}

/// A chart in chronological order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FourPillars {
    /// Solar year, starting at Lichun.
    pub year: GanZhi,
    /// Solar month, starting at a jie.
    pub month: GanZhi,
    /// Day on the chosen clock and rollover policy.
    pub day: GanZhi,
    /// Double hour, with Zi spanning 23:00 through 00:59.
    pub hour: GanZhi,
}

/// Invalid time or unavailable ephemeris.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// Local Gregorian year is outside 1900–2052.
    OutOfRange,
    /// Longitude must be finite and within ±180 degrees.
    InvalidLongitude,
    /// Geographic latitude must be finite and within ±90 degrees.
    InvalidLatitude,
    /// WGS84 ellipsoidal height must be finite and within ±100 km.
    InvalidHeight,
    /// Pole coordinates must be finite and within ±10 arcseconds.
    InvalidPolarMotion,
    /// UT1 minus UTC must be finite and within ±0.9 seconds.
    InvalidDut1,
    /// Missing or mismatched Earth orientation samples or unknown leap coverage.
    OutsideEop,
    /// Birth windows require a latitude between −66 and +66 degrees.
    UnsupportedLatitude,
    /// A time correction was nonfinite or at least a day in magnitude.
    InvalidTimeCorrection,
    /// The site or geometry admits no unique eastern intersection.
    UndefinedAxes,
    /// The two sites have no numerically unique spherical midpoint.
    UndefinedMidpoint,
    /// The local horizon does not bracket a complete sunrise day.
    UndefinedSolarDay,
    /// Placidus cusps cannot be resolved at this latitude and instant.
    UndefinedHouses,
    /// A longitude, relative speed or aspect tolerance is outside its domain.
    InvalidAspect,
    /// A TT search interval or list of longitude targets is invalid.
    InvalidEventSearch,
    /// Supplied bytes do not match the selected DE440s format.
    InvalidEphemeris,
    /// A position at reception or emission is unavailable for this model.
    OutsideEphemeris,
    /// Input denotes a leap second.
    LeapSecond,
    /// TT instant between the historical clock and UTC at the start of 1972.
    ClockGap,
    /// No such IANA identifier in this database.
    UnknownZone,
    /// A local clock jumped forward over the requested time.
    NonexistentTime,
    /// A local clock repeated the requested time.
    AmbiguousTime,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::OutOfRange => "supported civil years are 1900 through 2052",
            Self::InvalidLongitude => "expected a finite longitude from -180 to 180 degrees",
            Self::InvalidLatitude => "expected a finite latitude from -90 to 90 degrees",
            Self::InvalidHeight => "expected a finite height within 100000 meters of the ellipsoid",
            Self::InvalidPolarMotion => "expected finite pole coordinates within ±10 arcseconds",
            Self::InvalidDut1 => "expected finite UT1 minus UTC within ±0.9 seconds",
            Self::OutsideEop => "missing UTC midnight sample or outside leap coverage",
            Self::InvalidTimeCorrection => "expected finite time corrections smaller than one day",
            Self::UndefinedMidpoint => "no unique spherical midpoint for the sites",
            Self::UndefinedSolarDay => "no complete local sunrise day at this site and time",
            Self::UndefinedAxes => "no unique local axes at this site and time",
            Self::UnsupportedLatitude => "birth windows require latitude within ±66 degrees",
            Self::UndefinedHouses => "Placidus houses are undefined at this site and time",
            Self::InvalidAspect => "invalid aspect longitude, speed or orb",
            Self::InvalidEventSearch => "invalid TT interval or longitude targets",
            Self::InvalidEphemeris => "unexpected bytes for the selected DE440s format",
            Self::OutsideEphemeris => "time outside the selected ephemeris",
            Self::LeapSecond => "leap-second input is unsupported",
            Self::ClockGap => "no civil label at the 1972 time model change",
            Self::NonexistentTime => "time is in a local clock gap",
            Self::UnknownZone => "unknown IANA time zone",
            Self::AmbiguousTime => "time occurs twice, supply a resolved offset",
        })
    }
}

impl std::error::Error for Error {}

/// Apparent geocentric solar longitude crossing at whole-second resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SolarTerm {
    /// Target longitude in degrees in the range 0..360.
    pub longitude: u16,
    /// Seconds since 1970-01-01, approximating UT1 before 1972, UTC thereafter.
    pub unix_seconds: i64,
}

fn check_civil_year(year: i32) -> Result<(), Error> {
    if (1900..=2052).contains(&year) {
        Ok(())
    } else {
        Err(Error::OutOfRange)
    }
}

fn year_terms(year: i32) -> Result<&'static [i64; 24], Error> {
    let index = year.checked_sub(FIRST_YEAR).ok_or(Error::OutOfRange)?;
    TERMS.get(index as usize).ok_or(Error::OutOfRange)
}

/// The 24 terms of a Gregorian year, starting with Xiaohan (285°).
///
/// Returns [`Error::OutOfRange`] outside 1900–2052. The resolution of the
/// table is one second. Historical time scales and the precision of the model
/// matter for births close to a crossing.
pub fn solar_terms(year: i32) -> Result<impl ExactSizeIterator<Item = SolarTerm>, Error> {
    Ok(year_terms(year)?
        .iter()
        .enumerate()
        .map(|(i, &unix_seconds)| SolarTerm {
            longitude: ((285 + 15 * i) % 360) as u16,
            unix_seconds,
        }))
}

/// Compute the pillars for a Gregorian birth with an explicit civil offset.
///
/// Year and month change at the first stored second of the new period.
/// Day and hour use the supplied wall clock without any solar correction.
/// Returns an error for leap seconds or local years outside 1900–2052.
pub fn four_pillars(
    birth: DateTime<FixedOffset>,
    boundary: DayBoundary,
) -> Result<FourPillars, Error> {
    four_pillars_with_clock(birth, boundary, Clock::Civil)
}

/// Compute the day and hour on a selected clock. The physical instant alone
/// determines the solar year and month, even when the clock crosses a jie.
/// The input must be a non-leap second in local years 1900–2052.
///
/// ```
/// use wanxiang::{Clock, DateTime, DayBoundary, Longitude, four_pillars_with_clock};
/// let birth = DateTime::parse_from_rfc3339("2024-02-04T16:30:00+08:00")?;
/// let clock = Clock::LocalApparent(Longitude::from_degrees(116.4)?);
/// let chart = four_pillars_with_clock(birth, DayBoundary::SplitZi, clock)?;
/// assert_eq!(chart.year.to_string(), "甲辰");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
// Inline both dispatch points to let civil-only binaries omit the solar table.
#[inline]
pub fn four_pillars_with_clock(
    birth: DateTime<FixedOffset>,
    boundary: DayBoundary,
    mode: Clock,
) -> Result<FourPillars, Error> {
    let civil = solar::civil_time(birth)?;
    let (year, month, _) = solar_period(birth, civil.year())?;
    let clock = solar::read_clock(birth, civil, mode);
    // At local noon, JDN = days from CE + 1,721,425. Jia-Zi is JDN 11 mod 60.
    let day = clock.num_days_from_ce() + 1_721_425 - 11;
    let late_zi = clock.hour() == 23;
    let day_index = day + i32::from(late_zi && boundary == DayBoundary::ZiStart);
    let hour_day = day + i32::from(late_zi && boundary != DayBoundary::Midnight);
    let hour_branch = (clock.hour().div_ceil(2) % 12) as i32;
    Ok(FourPillars {
        year,
        month,
        day: GanZhi::cyclic(day_index),
        hour: GanZhi::cyclic(12 * hour_day + hour_branch),
    })
}

/// Solar year and month pillars at a query instant (流年, 流月).
///
/// Lichun opens a year, and each of the twelve jie opens a month.
/// A birthday, lunar month or change of day clock does not move either
/// boundary. The civil input limits are the same as for [four_pillars].
pub fn year_month(instant: DateTime<FixedOffset>) -> Result<(GanZhi, GanZhi), Error> {
    let civil = solar::civil_time(instant)?;
    let (year, month, _) = solar_period(instant, civil.year())?;
    Ok((year, month))
}

// Also return the number of jie reached since January 1 for luck periods.
fn solar_period(birth: DateTime<FixedOffset>, year: i32) -> Result<(GanZhi, GanZhi, usize), Error> {
    // Even at extreme offsets the first and last jie fall inside the same
    // local year. The first two jie open Chou and Yin respectively.
    let terms = year_terms(year)?;
    let elapsed = terms.partition_point(|&t| t <= birth.timestamp());
    let jie = elapsed.div_ceil(2) as i32;
    let solar_year = year - i32::from(jie < 2);
    let year_index = solar_year - 4;
    let month_from_yin = (jie + 10) % 12;

    Ok((
        GanZhi::cyclic(year_index),
        GanZhi::cyclic(12 * year_index + 2 + month_from_yin),
        jie as usize,
    ))
}
