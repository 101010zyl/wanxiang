//! Earth rotation, local angles, geometric states, apparent positions and lunar nodes.
//!
//! Wanxiang uses routines and computations derived from IAU SOFA under
//! license via unmodified sofars 0.6.3. Wanxiang is neither provided nor
//! endorsed by SOFA. We use its sidereal angle, obliquity, nutation,
//! lunar node and planetary arguments, geocentric TDB correction and atomic time offsets
//! with our own interpolation of ΔT and horizon geometry.
//! See bindings/NOTICE-SOFARS.txt for the applicable terms.
//!
//! ```
//! use wanxiang::{astro::Epoch, DateTime};
//! let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00+00:00")?;
//! // Illustrative UT1 − UTC and TT − UT1 in seconds.
//! let epoch = Epoch::new(birth, 0.355, 63.829)?;
//! let axes = epoch.axes(0.0, 51.5)?;
//! assert!((0.0..360.0).contains(&axes.ascendant));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{DateTime, Error, FixedOffset, solar};
use chrono::Datelike;
use sofars::{
    consts::{DAYSEC, DJ00},
    erst::gst06,
    pnp::{nut06a, nut80, pn06},
    ts::{dat, dtdb},
};

// Preserve the original public paths for callers of the astronomy feature.
pub use crate::{
    indian::{
        DashaLord, DashaPeriod, DashaYear, Drishti, Ingress, Mahadasha, Nakshatra, vimshottari,
    },
    sensitivity::{BirthChange, ChangeKind},
    western::{Aspect, AspectPhase, HouseSystem, Houses, Transit, major_aspect},
};
mod clock;
mod delta_t;
mod eop;
mod events;
mod local_events;
mod luminaries;
mod nodes;
mod observer;
mod solar_day;
mod spk;
pub use clock::clock_from_tt;
pub(crate) use clock::{TT_RANGE, epoch_at};
pub use eop::{EarthOrientation, EopSample, earth_orientation};
pub use events::{EventKind, LongitudeEvent};
pub(crate) use events::{bisect, distance};
pub use local_events::{DayClock, Horizon, HorizonStatus, LocalDay, LocalEvent, LocalEventKind};
pub(crate) use luminaries::{BODIES, motion};
pub use luminaries::{Body, Luminaries, Motion, Planet, Position};
pub use nodes::LunarNodes;
pub use observer::{Observation, PolarMotion, Site, Station};
pub use solar_day::SolarDay;
pub use spk::{De440s, GeometricState, StateCenter, StateTarget};

/// How the automatic clock estimate treats the resolved Greenwich label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeModel {
    /// Before 1972 the label approximates UT1, including early UTC years.
    Historical,
    /// UTC with the known leap schedule and sampled Earth rotation.
    Estimated,
    /// From July 2025, allow for predicted rotation and an unchanged leap offset.
    Projected,
}

/// Corrections in seconds for [Epoch::new], with their time convention.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeEstimate {
    /// UT1 minus the Greenwich label, zero in the historical model.
    pub ut1_minus_clock_seconds: f64,
    /// TT minus UT1 from the offline ΔT table.
    pub delta_t_seconds: f64,
    /// Convention selected by the Greenwich date, independent of local offset.
    pub model: TimeModel,
}

fn delta_t_seconds(seconds: i64, nanos: u32) -> f64 {
    // The table extends past both year limits to cover every legal offset.
    let elapsed = seconds - delta_t::START;
    let i = (elapsed / delta_t::STEP) as usize;
    let fraction =
        ((elapsed % delta_t::STEP) as f64 + f64::from(nanos) * 1e-9) / delta_t::STEP as f64;
    let a = delta_t::MILLIS[i];
    let b = delta_t::MILLIS[i + 1];
    (f64::from(a) + fraction * f64::from(b - a)) / 1000.0
}

const TT_MINUS_TAI: f64 = 32.184;

fn tai_minus_utc(date: crate::NaiveDate) -> Result<f64, Error> {
    dat(date.year(), date.month() as i32, date.day() as i32, 0.0)
        .map_err(|_| Error::InvalidTimeCorrection)
}

fn tt_minus_utc(date: crate::NaiveDate) -> Result<f64, Error> {
    Ok(tai_minus_utc(date)? + TT_MINUS_TAI)
}

/// Estimate clock corrections without consulting the system or network.
/// For observational work supply corrections directly to [Epoch::new].
pub fn estimate_time(instant: DateTime<FixedOffset>) -> Result<TimeEstimate, Error> {
    solar::civil_time(instant)?;
    let delta_t_seconds = delta_t_seconds(instant.timestamp(), instant.timestamp_subsec_nanos());
    // Interpolate the smooth ΔT, then apply any leap at its exact UTC date.
    let date = instant.naive_utc().date();
    let (ut1_minus_clock_seconds, model) = if date.year() < 1972 {
        (0.0, TimeModel::Historical)
    } else {
        let model = if (date.year(), date.month()) >= (2025, 7) {
            TimeModel::Projected
        } else {
            TimeModel::Estimated
        };
        (tt_minus_utc(date)? - delta_t_seconds, model)
    };
    Ok(TimeEstimate {
        ut1_minus_clock_seconds,
        delta_t_seconds,
        model,
    })
}

/// One resolved instant with explicit Earth rotation and dynamical time.
#[derive(Clone, Copy, Debug)]
pub struct Epoch {
    midnight: f64,
    tt: f64,
    tt_seconds: f64,
    ut1: f64,
    gast: f64,
    tilt: f64,
    dpsi: f64,
}

/// Ecliptic longitudes in degrees from zero up to but excluding 360.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    /// Eastern intersection with the geometric horizon.
    pub ascendant: f64,
    /// Western intersection with the geometric horizon.
    pub descendant: f64,
    /// Upper meridian transit, even when below the horizon.
    pub midheaven: f64,
    /// Lower meridian transit.
    pub imum_coeli: f64,
}

/// Aries (1) through Pisces (12) for a longitude in `[0, 360)` degrees.
/// The caller chooses the zodiac origin.
pub fn zodiac_sign(longitude: f64) -> Option<u8> {
    if !(0.0..360.0).contains(&longitude) {
        return None;
    }
    Some((longitude / 30.0) as u8 + 1)
}

// A tiny negative angle can round to a full turn after rem_euclid.
pub(crate) fn wrap(degrees: f64) -> f64 {
    let angle = degrees.rem_euclid(360.0);
    if angle == 360.0 { 0.0 } else { angle }
}

// Both arguments are in [0, 360). Subtract before rounding at a wrap.
pub(crate) fn advance(angle: f64, offset: f64) -> f64 {
    if angle >= 360.0 - offset {
        angle - (360.0 - offset)
    } else {
        wrap(angle + offset)
    }
}

impl Axes {
    pub(crate) fn from_angles(ascendant: f64, midheaven: f64) -> Self {
        Self {
            ascendant,
            descendant: advance(ascendant, 180.0),
            midheaven,
            imum_coeli: advance(midheaven, 180.0),
        }
    }
}

impl Epoch {
    /// Resolve two corrections in seconds at this instant. The first is
    /// UT1 minus the Greenwich clock label, normally DUT1 from 1972 or
    /// zero under the earlier UT1 convention. The second is TT minus UT1
    /// (ΔT). Each must be finite and strictly less than a day in magnitude.
    /// The local year must be 1900–2052. Leap-second labels are rejected.
    pub fn new(
        instant: DateTime<FixedOffset>,
        ut1_minus_clock_seconds: f64,
        delta_t_seconds: f64,
    ) -> Result<Self, Error> {
        solar::civil_time(instant)?;
        if !(ut1_minus_clock_seconds.abs() < DAYSEC && delta_t_seconds.abs() < DAYSEC) {
            return Err(Error::InvalidTimeCorrection);
        }
        let seconds = instant.timestamp();
        let midnight = 2440587.5 + seconds.div_euclid(86400) as f64;
        let elapsed =
            seconds.rem_euclid(86400) as f64 + f64::from(instant.timestamp_subsec_nanos()) * 1e-9;
        let ut1 = (elapsed + ut1_minus_clock_seconds) / DAYSEC;
        let tt = ut1 + delta_t_seconds / DAYSEC;
        let tt_seconds = clock::to_tt(instant, ut1_minus_clock_seconds + delta_t_seconds);
        Ok(Self::from_days(midnight, ut1, tt, tt_seconds))
    }

    fn from_days(midnight: f64, ut1: f64, tt: f64, tt_seconds: f64) -> Self {
        Self::from_nutation(midnight, ut1, tt, tt_seconds, nut06a(midnight, tt))
    }

    fn from_nutation(
        midnight: f64,
        ut1: f64,
        tt: f64,
        tt_seconds: f64,
        (dpsi, deps): (f64, f64),
    ) -> Self {
        let (eps, _, _, _, _, rotation) = pn06(midnight, tt, dpsi, deps);
        Self {
            ut1,
            midnight,
            tt,
            tt_seconds,
            gast: gst06(midnight, ut1, midnight, tt, &rotation),
            tilt: eps + deps,
            dpsi,
        }
    }

    // Sample continuous TT even when the interval crosses a UTC leap.
    fn motion_epochs(self) -> [Self; 2] {
        [-60.0, 60.0].map(|seconds| {
            let dt = seconds / DAYSEC;
            Self::from_days(
                self.midnight,
                self.ut1 + dt,
                self.tt + dt,
                self.tt_seconds + seconds,
            )
        })
    }

    /// Greenwich apparent sidereal angle in degrees, IAU 2006/2000A.
    pub fn gast_deg(self) -> f64 {
        wrap(self.gast.to_degrees())
    }

    /// True obliquity of date in degrees.
    pub fn obliquity_deg(self) -> f64 {
        self.tilt.to_degrees()
    }

    /// Lahiri offset in degrees on the true ecliptic of date. Subtract
    /// it once from a tropical longitude on that same plane. Uses the
    /// revised 1956 origin and scalar IAE precession, with IAU 2000A
    /// nutation adjusted for IAU 2006 at the instant of the chart.
    pub fn lahiri_deg(self) -> f64 {
        // Recover the mean origin from the 1956 true value, then pair
        // the mean offset with the chart's own nutation in longitude.
        const BASE: f64 = 2435553.5;
        const T0: f64 = (BASE - DJ00) / 36525.0;
        let t = ((self.midnight - BASE) + self.tt) / 36525.0;
        let linear = 5029.0966 + 2.22226 * T0 - 0.000042 * T0 * T0;
        let quadratic = 1.11161 - 0.000127 * T0;
        let precession = t * (linear + t * (quadratic - 0.000113 * t));
        (83700.658 + precession) / 3600.0 + (self.dpsi - nut80(BASE, 0.0).0).to_degrees()
    }

    /// Continuous TT seconds since 2000-01-01 12:00:00 TT.
    pub fn tt_seconds(self) -> f64 {
        self.tt_seconds
    }

    /// Seconds since JD 2451545.0 TDB, using the geocentric TDB−TT correction.
    pub fn tdb_seconds(self) -> f64 {
        let correction = dtdb(self.midnight, self.tt, 0.0, 0.0, 0.0, 0.0);
        (self.midnight - DJ00) * DAYSEC + (self.tt * DAYSEC + correction)
    }

    pub(crate) fn local_angles(
        self,
        longitude: f64,
        latitude_deg: f64,
    ) -> Result<(f64, f64), Error> {
        if !(-180.0..=180.0).contains(&longitude) {
            return Err(Error::InvalidLongitude);
        }
        if !(-90.0..=90.0).contains(&latitude_deg) {
            return Err(Error::InvalidLatitude);
        }
        if latitude_deg.abs() == 90.0 {
            return Err(Error::UndefinedAxes);
        }
        Ok((self.gast + longitude.to_radians(), self.tilt))
    }

    /// Tropical longitudes of the four chart angles.
    /// East-positive longitude (±180°) and geodetic latitude (±90°).
    /// Ignore polar motion, refraction and deflection of the vertical.
    /// At a pole, coincident planes or a grazing intersection return
    /// [Error::UndefinedAxes].
    pub fn axes(self, longitude: f64, latitude_deg: f64) -> Result<Axes, Error> {
        // Keep the supplied precision. Rounding can swap roots near grazing.
        let (local, tilt) = self.local_angles(longitude, latitude_deg)?;
        intersections(local, latitude_deg.to_radians(), tilt)
    }

    /// Longitudes of the same four directions with the [Lahiri
    /// offset](Self::lahiri_deg) subtracted on the same plane.
    pub fn lahiri_axes(self, longitude: f64, latitude_deg: f64) -> Result<Axes, Error> {
        let tropical = self.axes(longitude, latitude_deg)?;
        let zero = self.lahiri_deg();
        Ok(Axes::from_angles(
            wrap(tropical.ascendant - zero),
            wrap(tropical.midheaven - zero),
        ))
    }
}

pub(crate) fn intersections(local: f64, latitude: f64, tilt: f64) -> Result<Axes, Error> {
    let (s, c) = local.sin_cos();
    let (sp, cp) = latitude.sin_cos();
    let (se, ce) = tilt.sin_cos();
    // Zero altitude requires a cos(λ) + b sin(λ) = 0. Choose the
    // intersection with positive east projection, which can flip near a pole.
    let a = cp * c;
    let b = cp * s * ce + sp * se;
    let norm = a.hypot(b);
    let east = b * s + a * c * ce;
    if norm < 1e-12 || east.abs() < 1e-12 * norm {
        return Err(Error::UndefinedAxes);
    }
    let asc = a.atan2(-b).to_degrees() + if east < 0.0 { 180.0 } else { 0.0 };
    let mc = s.atan2(c * ce).to_degrees();
    Ok(Axes::from_angles(wrap(asc), wrap(mc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_longitude_and_singular_horizons() {
        let tilt = 23.44_f64.to_radians();
        let quarter = std::f64::consts::FRAC_PI_2;
        let near_zero = intersections(-quarter, 0.0, tilt).unwrap();
        assert!(near_zero.ascendant < 1e-12);
        assert_eq!(near_zero.midheaven, 270.0);
        assert_eq!(wrap(-f64::EPSILON), 0.0);

        // If the zenith is the ecliptic pole, there is no unique intersection.
        assert_eq!(
            intersections(-quarter, quarter - tilt, tilt),
            Err(Error::UndefinedAxes)
        );
        // Zero east component when sin(local) = −cot(latitude) cot(tilt).
        let lat = 70.0_f64.to_radians();
        let tangent = (-1.0 / (lat.tan() * tilt.tan())).asin();
        assert_eq!(intersections(tangent, lat, tilt), Err(Error::UndefinedAxes));
        let before = intersections(tangent - 1e-6, lat, tilt).unwrap();
        let after = intersections(tangent + 1e-6, lat, tilt).unwrap();
        assert!((after.ascendant - before.ascendant).abs() > 179.99);
        assert!((after.midheaven - before.midheaven).abs() < 0.001);
    }
}
