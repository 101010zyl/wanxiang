use super::{Body, DAYSEC, DJ00, De440s, Epoch, Error, Position, bisect, wrap};
use chrono::NaiveDate;

/// Geometric sunrise to sunrise at a site, in TT seconds from J2000.
/// Use the apparent geocentric solar center with no atmospheric refraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarDay {
    /// Local mean solar date of the opening sunrise.
    pub sunrise_date: NaiveDate,
    /// Inclusive opening sunrise.
    pub sunrise_tt_seconds: f64,
    /// Sunset between the two sunrises.
    pub sunset_tt_seconds: f64,
    /// Exclusive closing sunrise.
    pub next_sunrise_tt_seconds: f64,
    /// Local apparent solar hour at the input instant, in [0, 24).
    pub apparent_hour: f64,
}

impl Position {
    // True equator of date. Include ecliptic latitude in both coordinates.
    pub(crate) fn equatorial(self, tilt: f64) -> (f64, f64) {
        let (sl, cl) = self.tropical_deg.to_radians().sin_cos();
        let (sb, cb) = self.latitude_deg.to_radians().sin_cos();
        let (se, ce) = tilt.sin_cos();
        let x = cb * cl;
        let y = cb * sl * ce - sb * se;
        (y.atan2(x), (cb * sl * se + sb * ce).atan2(x.hypot(y)))
    }
}

impl Epoch {
    /// At the specified east longitude and geodetic latitude in degrees,
    /// find the local solar day containing this instant. Hold TT−UT1 fixed
    /// over the search. Require sunrise and sunset in the corresponding
    /// local mean half-days. Return [Error::UndefinedSolarDay] if a bracket
    /// is missing, including polar day and night.
    pub fn solar_day(
        self,
        kernel: &De440s<'_>,
        longitude: f64,
        latitude: f64,
    ) -> Result<SolarDay, Error> {
        let (local, tilt) = self.local_angles(longitude, latitude)?;
        let [sun] = self.directions(Some(kernel), [Body::Sun])?;
        let (ra, _) = sun.equatorial(tilt);
        let apparent_hour = wrap((local - ra).to_degrees() + 180.) / 15.;
        let dt = (self.tt - self.ut1) * DAYSEC;
        let east = longitude.to_radians();
        let (sp, cp) = latitude.to_radians().sin_cos();
        let altitude = |t: f64| {
            let day = (t / DAYSEC).floor();
            let tt = (t - day * DAYSEC) / DAYSEC;
            let e = Epoch::from_days(DJ00 + day, tt - dt / DAYSEC, tt, t);
            let [sun] = e.directions(Some(kernel), [Body::Sun])?;
            let (ra, dec) = sun.equatorial(e.tilt);
            Ok(sp * dec.sin() + cp * dec.cos() * (e.gast + east - ra).cos())
        };
        let crossing = |day: i64, rising: bool| {
            let noon = day as f64 * DAYSEC - longitude * 240. + dt;
            let left = if rising { noon - DAYSEC / 2. } else { noon };
            let right = left + DAYSEC / 2.;
            if (altitude(left)? < 0.) != rising || (altitude(right)? < 0.) == rising {
                return Err(Error::UndefinedSolarDay);
            }
            bisect(left, right, rising, altitude)
        };
        let mut day = (self.midnight - DJ00 + 0.5 + self.ut1 + longitude / 360.).floor() as i64;
        let today = crossing(day, true)?;
        let t = self.tt_seconds();
        let (rise, next) = if t < today {
            day -= 1;
            (crossing(day, true)?, today)
        } else {
            (today, crossing(day + 1, true)?)
        };
        let set = crossing(day, false)?;
        if !(rise < set && set < next && (rise..next).contains(&t)) {
            return Err(Error::UndefinedSolarDay);
        }
        Ok(SolarDay {
            sunrise_date: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()
                + chrono::TimeDelta::days(day),
            sunrise_tt_seconds: rise,
            sunset_tt_seconds: set,
            next_sunrise_tt_seconds: next,
            apparent_hour,
        })
    }
}
