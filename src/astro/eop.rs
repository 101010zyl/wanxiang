use super::{DAYSEC, PolarMotion, TT_MINUS_TAI, tai_minus_utc};
use crate::{DateTime, Error, FixedOffset, NaiveDate, solar};
use chrono::Timelike;

/// One IERS Earth orientation record at 00:00 UTC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EopSample {
    /// Integer Modified Julian Date (UTC).
    pub mjd: i32,
    /// UT1 minus UTC in seconds, within ±0.9.
    pub dut1_seconds: f64,
    /// Pole coordinates in arcseconds.
    pub polar_motion: PolarMotion,
    /// True for a predicted UT1 minus UTC.
    pub dut1_predicted: bool,
    /// True for predicted pole coordinates.
    pub polar_motion_predicted: bool,
}

/// Corrections for [super::Epoch::new] and [super::Epoch::observe] at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarthOrientation {
    /// Modified Julian Date at the preceding or coincident UTC midnight.
    pub mjd: i32,
    /// Fraction of the actual UTC day elapsed, including its leap adjustment.
    pub fraction: f64,
    /// TAI minus UTC in seconds at the instant.
    pub tai_minus_utc_seconds: f64,
    /// UT1 minus UTC in seconds.
    pub dut1_seconds: f64,
    /// TT minus UT1 in seconds.
    pub delta_t_seconds: f64,
    /// Pole coordinates in arcseconds.
    pub polar_motion: PolarMotion,
    /// True if any contributing UT1 minus UTC is predicted.
    pub dut1_predicted: bool,
    /// True if any contributing pole position is predicted.
    pub polar_motion_predicted: bool,
}

impl EopSample {
    fn validate(self, date: NaiveDate) -> Result<(), Error> {
        // Modern UTC through 2027-01-01 00:00 UTC (IERS Bulletin C 72).
        if self.mjd != date.to_epoch_days() + 40_587 || !(41_317..=61_406).contains(&self.mjd) {
            return Err(Error::OutsideEop);
        }
        validate_dut1(self.dut1_seconds)?;
        self.polar_motion.validate()
    }
}

fn validate_dut1(seconds: f64) -> Result<(), Error> {
    if !(-0.9..=0.9).contains(&seconds) {
        return Err(Error::InvalidDut1);
    }
    Ok(())
}

/// Interpolate UT1−TAI and polar motion from consecutive UTC midnights.
/// Supply the resolved UTC day's sample and the next one. At exact
/// midnight the latter may be omitted and has no weight. All supplied
/// records are checked. Only 1972-01-01 through 2027-01-01 00:00 UTC
/// inclusive have leap coverage here. After civil validation, missing coverage returns
/// [Error::OutsideEop] without falling back to [super::estimate_time].
pub fn earth_orientation(
    instant: DateTime<FixedOffset>,
    today: EopSample,
    tomorrow: Option<EopSample>,
) -> Result<EarthOrientation, Error> {
    solar::civil_time(instant)?;
    let utc = instant.naive_utc();
    let elapsed = f64::from(utc.num_seconds_from_midnight()) + f64::from(utc.nanosecond()) * 1e-9;
    at_elapsed(utc.date(), elapsed, today, tomorrow)
}

// A continuous search can also land inside an inserted second.
pub(super) fn at_elapsed(
    date: NaiveDate,
    elapsed: f64,
    today: EopSample,
    tomorrow: Option<EopSample>,
) -> Result<EarthOrientation, Error> {
    today.validate(date)?;
    let tai = tai_minus_utc(date)?;
    let next_date = date.succ_opt().ok_or(Error::OutsideEop)?;
    if let Some(next) = tomorrow {
        next.validate(next_date)?;
    }

    let mut sample = today;
    let mut fraction = 0.;
    if elapsed > 0. {
        let next = tomorrow.ok_or(Error::OutsideEop)?;
        let step = tai_minus_utc(next_date)? - tai;
        fraction = elapsed / (DAYSEC + step);
        let lerp = |a: f64, b: f64| a + fraction * (b - a);
        // Express both UT1−TAI endpoints relative to today's atomic offset.
        let end = next.dut1_seconds - step;
        validate_dut1(end)?;
        sample.dut1_seconds = lerp(today.dut1_seconds, end);
        let a = today.polar_motion;
        let b = next.polar_motion;
        sample.polar_motion = PolarMotion {
            xp_arcsec: lerp(a.xp_arcsec, b.xp_arcsec),
            yp_arcsec: lerp(a.yp_arcsec, b.yp_arcsec),
        };
        sample.dut1_predicted |= next.dut1_predicted;
        sample.polar_motion_predicted |= next.polar_motion_predicted;
    }
    Ok(EarthOrientation {
        mjd: sample.mjd,
        fraction,
        tai_minus_utc_seconds: tai,
        dut1_seconds: sample.dut1_seconds,
        delta_t_seconds: tai + TT_MINUS_TAI - sample.dut1_seconds,
        polar_motion: sample.polar_motion,
        dut1_predicted: sample.dut1_predicted,
        polar_motion_predicted: sample.polar_motion_predicted,
    })
}
