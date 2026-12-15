//! Solar clock labels, independent of civil time-zone rules.
use crate::{DateTime, Error, FixedOffset, NaiveDateTime, TimeDelta, check_civil_year, eot};
use chrono::Datelike;

/// East-positive geographic longitude, in whole microdegrees.
///
/// Both antimeridian labels are valid. They intentionally yield solar dates
/// one day apart. Latitude does not enter the geocentric hour angle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Longitude(i32);

impl Longitude {
    /// Accept a finite value in [-180, 180]. Round to the nearest microdegree,
    /// with half steps away from zero.
    pub fn from_degrees(degrees: f64) -> Result<Self, Error> {
        if !(-180.0..=180.0).contains(&degrees) {
            return Err(Error::InvalidLongitude);
        }
        Self::from_microdegrees((degrees * 1_000_000.0).round() as i32)
    }

    /// Accept an exact value between −180,000,000 and +180,000,000 inclusive.
    pub const fn from_microdegrees(value: i32) -> Result<Self, Error> {
        if value < -180_000_000 || value > 180_000_000 {
            return Err(Error::InvalidLongitude);
        }
        Ok(Self(value))
    }

    /// Get the signed integer coordinate without floating-point conversion.
    pub const fn microdegrees(self) -> i32 {
        self.0
    }

    /// Mean solar time east of Greenwich advances four minutes per degree.
    pub const fn time_offset(self) -> TimeDelta {
        TimeDelta::microseconds(self.0 as i64 * 240)
    }
}

/// Clock used to select the day and hour. Never changes the instant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clock {
    /// Use the given local offset, including any daylight saving time.
    Civil,
    /// Use the Greenwich clock plus the geographic longitude offset.
    LocalMean(Longitude),
    /// Add the equation of time to local mean solar time.
    LocalApparent(Longitude),
}

pub(super) fn civil_time(birth: DateTime<FixedOffset>) -> Result<NaiveDateTime, Error> {
    if birth.timestamp_subsec_nanos() >= 1_000_000_000 {
        return Err(Error::LeapSecond);
    }
    let local = birth
        .naive_utc()
        .checked_add_offset(*birth.offset())
        .ok_or(Error::OutOfRange)?;
    check_civil_year(local.year())?;
    Ok(local)
}

/// Read a civil or solar clock without creating a new physical instant.
///
/// Solar modes start from the Greenwich time label (UT1 before 1972, UTC as
/// a proxy for UT1 thereafter). They remove the entire civil offset, including
/// DST, exactly once. No DUT1 or atmospheric correction is applied.
/// The returned wall date may cross a year boundary. It is not a UTC instant.
/// The input must be a non-leap second in local years 1900–2052.
pub fn clock_time(birth: DateTime<FixedOffset>, clock: Clock) -> Result<NaiveDateTime, Error> {
    let civil = civil_time(birth)?;
    Ok(read_clock(birth, civil, clock))
}

#[inline]
pub(super) fn read_clock(
    birth: DateTime<FixedOffset>,
    civil: NaiveDateTime,
    clock: Clock,
) -> NaiveDateTime {
    // A validated civil year leaves ample headroom in Chrono on both sides.
    match clock {
        Clock::Civil => civil,
        Clock::LocalMean(lon) => birth.naive_utc() + lon.time_offset(),
        Clock::LocalApparent(lon) => birth.naive_utc() + lon.time_offset() + interpolate(birth),
    }
}

/// Apparent minus mean solar time at the given instant, rounded to nanoseconds.
///
/// Uses six neighboring DE421 samples. Numerical resolution is finer than
/// physical accuracy. Rejects leap seconds and local years outside 1900–2052.
pub fn equation_of_time(birth: DateTime<FixedOffset>) -> Result<TimeDelta, Error> {
    civil_time(birth)?;
    Ok(interpolate(birth))
}

fn interpolate(birth: DateTime<FixedOffset>) -> TimeDelta {
    use eot::{SAMPLES, START, STEP, TICKS_PER_SECOND};
    let seconds = birth.timestamp() - START;
    let left = (seconds / STEP) as usize;
    let fraction = (seconds % STEP) as f64 + f64::from(birth.timestamp_subsec_nanos()) * 1e-9;
    // The generator pads both ends so the interval always lies between
    // nodes 2 and 3. Neville's algorithm evaluates the degree-five polynomial.
    let x = 2.0 + fraction / STEP as f64;
    let mut y: [f64; 6] = std::array::from_fn(|i| f64::from(SAMPLES[left - 2 + i]));
    for span in 1..6 {
        for i in 0..6 - span {
            y[i] += (x - i as f64) * (y[i + 1] - y[i]) / span as f64;
        }
    }
    // Match the input tick. Rounding a decreasing correction to microseconds
    // would turn a 1 ns step across a rounding threshold into a 999 ns reversal.
    TimeDelta::nanoseconds((y[0] * (1_000_000_000.0 / TICKS_PER_SECOND)).round() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn each_interior_knot_recovers_the_stored_value() {
        for (i, &sample) in eot::SAMPLES.iter().enumerate() {
            let t = DateTime::<Utc>::from_timestamp(eot::START + i as i64 * eot::STEP, 0)
                .unwrap()
                .fixed_offset();
            if (1900..=2052).contains(&t.year()) {
                assert_eq!(
                    equation_of_time(t).unwrap().num_nanoseconds(),
                    Some(i64::from(sample) * 31_250_000)
                );
                let tick = TimeDelta::nanoseconds(1);
                for side in [t - tick, t + tick] {
                    assert_eq!(equation_of_time(side), equation_of_time(t));
                }
            }
        }
    }
}
