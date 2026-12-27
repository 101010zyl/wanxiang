use super::{Chart, HouseSystem};
use crate::{
    Error,
    astro::{De440s, Epoch, TT_RANGE, epoch_at},
};

/// Independently resolved instant and birth site for relationship calculations.
#[derive(Clone, Copy, Debug)]
pub struct Birth {
    /// Instant, including the caller's Earth rotation and clock corrections.
    pub epoch: Epoch,
    /// East longitude in degrees.
    pub longitude: f64,
    /// Geodetic latitude in degrees.
    pub latitude: f64,
}

/// How to locate an unadjusted time-midpoint chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DavisonMethod {
    /// Average the signed coordinates separately, without unwrapping longitude.
    Uncorrected,
    /// Halfway along the shorter great-circle arc.
    Spherical,
}

/// Real sky at the midpoint of the two birth instants in continuous TT.
#[derive(Clone, Debug, PartialEq)]
pub struct Davison {
    /// TT seconds from J2000.
    pub tt_seconds: f64,
    /// East longitude of the chosen midpoint, in degrees.
    pub longitude: f64,
    /// Latitude of the chosen midpoint, in degrees.
    pub latitude: f64,
    /// Tropical chart at this time and place.
    pub chart: Chart,
}

fn spherical(a: Birth, b: Birth) -> Result<(f64, f64), Error> {
    // Half the sum of the unit vectors in a frame rotated to mean longitude.
    // Compute cos(half separation) from the distance to opposition in degrees
    // so nearly antipodal sites do not cancel after conversion to radians.
    let half_cos = |a: f64, b: f64| {
        let (lo, hi) = (a.min(b), a.max(b));
        let gap = if hi >= 90. {
            (180. - hi) + lo
        } else {
            (180. + lo) - hi
        };
        (0.5 * gap).to_radians().sin()
    };
    let s = a.latitude.midpoint(b.latitude).to_radians().sin();
    // Keep each distance to the pole before averaging near-polar latitudes.
    let pole = 90_f64.copysign(s);
    let c = (pole - a.latitude)
        .midpoint(pole - b.latitude)
        .abs()
        .to_radians()
        .sin();
    let r = half_cos(a.latitude, b.latitude);
    let x = c * r * half_cos(a.longitude, b.longitude);
    let y = s
        * ((a.latitude - b.latitude) * 0.5).to_radians().sin()
        * ((b.longitude - a.longitude) * 0.5).to_radians().sin();
    let z = s * r;
    let horizontal = x.hypot(y);
    let norm = horizontal.hypot(z);
    // At antipodes the entire great circle of bisectors is equidistant.
    if 2. * norm <= 1e-12 {
        return Err(Error::UndefinedMidpoint);
    }
    if horizontal <= norm * 1e-14 {
        return Err(Error::UndefinedAxes);
    }
    let mut lon = a.longitude.midpoint(b.longitude) + y.atan2(x).to_degrees();
    if lon >= 180. {
        lon -= 360.;
    } else if lon < -180. {
        lon += 360.;
    }
    Ok((lon, z.atan2(horizontal).to_degrees()))
}

impl Birth {
    /// Compute the mean TT first, then evaluate the automatic ΔT model
    /// there. No MC correction is applied. See docs/davison.md.
    pub fn davison(
        self,
        other: Self,
        kernel: &De440s<'_>,
        method: DavisonMethod,
        system: HouseSystem,
    ) -> Result<Davison, Error> {
        for b in [self, other] {
            b.epoch.local_angles(b.longitude, b.latitude)?;
        }
        let tt_seconds = self.epoch.tt_seconds().midpoint(other.epoch.tt_seconds());
        if !TT_RANGE.contains(&tt_seconds) {
            return Err(Error::OutOfRange);
        }
        let (longitude, latitude) = match method {
            DavisonMethod::Uncorrected => (
                self.longitude.midpoint(other.longitude),
                self.latitude.midpoint(other.latitude),
            ),
            DavisonMethod::Spherical => spherical(self, other)?,
        };
        let chart = Chart::new(epoch_at(tt_seconds)?, kernel, longitude, latitude, system)?;
        Ok(Davison {
            tt_seconds,
            longitude,
            latitude,
            chart,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn near_polar_sites_keep_their_relative_distances() {
        // Sum of the two unit vectors using the exact binary64 inputs at
        // 60 decimal digits. Reflecting across the equator preserves longitude.
        for sign in [-1., 1.] {
            let a = Birth {
                epoch: epoch_at(0.).unwrap(),
                longitude: 7.8,
                latitude: sign * 89.999999999999,
            };
            let b = Birth {
                longitude: 97.8,
                latitude: sign * 89.999999999997,
                ..a
            };
            let (lon, lat) = spherical(a, b).unwrap();
            assert!((lon - 79.44655294218234).abs() < 1e-11);
            assert!((lat - sign * 89.99999999999842).abs() < 1e-12);
            assert_eq!(spherical(a, b), spherical(b, a));
        }
    }

    #[test]
    fn dateline_antipodes_and_midpoint_pole() {
        let site = |longitude, latitude| Birth {
            epoch: epoch_at(0.).unwrap(),
            longitude,
            latitude,
        };
        assert_eq!(spherical(site(179., 0.), site(-179., 0.)), Ok((-180., 0.)));
        assert_eq!(
            spherical(site(10., 20.), site(-170., -20.)),
            Err(Error::UndefinedMidpoint)
        );
        assert_eq!(
            spherical(site(0., 60.), site(180., 60.)),
            Err(Error::UndefinedAxes)
        );
        // A pair mirrored across the equator stays exactly on it, even
        // just outside the rejection threshold on either side of opposition.
        for (east, expected) in [
            (-169.9999999999, -79.99999999995),
            (-170.0000000001, 99.99999999995),
        ] {
            let a = site(10., 20.);
            let b = site(east, -20.);
            assert_eq!(spherical(a, b), spherical(b, a));
            let (lon, lat) = spherical(a, b).unwrap();
            assert!((lon - expected).abs() < 1e-12);
            assert_eq!(lat, 0.);
        }
        let (lon, lat) = spherical(site(0., 45.), site(90., 45.)).unwrap();
        assert!((lon - 45.).abs() < 1e-12);
        // Unit vector sum is proportional to (1,1,2).
        assert!((lat - 2_f64.sqrt().atan().to_degrees()).abs() < 1e-12);
    }
}
