//! WGS84 station and Earth orientation via unmodified sofars 0.6.3.
//! SOFA does not provide or endorse Wanxiang. See bindings/NOTICE-SOFARS.txt.

use super::{Body, De440s, Epoch, luminaries::C, wrap};
use crate::Error;
use sofars::{
    astro::pvtob,
    consts::DAS2R,
    pnp::{c2teqx, fw2m, pfw06, pom00, sp00},
    vm::{c2s, rxp, sxp, trxpv},
};

/// Fixed observing site on or near Earth, referred to WGS84.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Longitude in degrees, positive east, within ±180°.
    pub east_deg: f64,
    /// Geodetic latitude in degrees, positive north, within ±90°.
    pub latitude_deg: f64,
    /// Height above the reference ellipsoid in meters, within ±100,000 m.
    pub height_m: f64,
}

/// IERS pole coordinates at reception, each within ±10 arcseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarMotion {
    /// Component along the Greenwich meridian in arcseconds.
    pub xp_arcsec: f64,
    /// Component along the 90° west meridian in arcseconds.
    pub yp_arcsec: f64,
}

impl PolarMotion {
    /// Approximation that neglects both pole coordinates.
    pub const ZERO: Self = Self {
        xp_arcsec: 0.,
        yp_arcsec: 0.,
    };

    pub(super) fn validate(self) -> Result<(), Error> {
        if !(self.xp_arcsec.abs() <= 10. && self.yp_arcsec.abs() <= 10.) {
            return Err(Error::InvalidPolarMotion);
        }
        Ok(())
    }
}

/// Geocentric state of the terrestrial station at reception in GCRS axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    /// Position in kilometers.
    pub position_km: [f64; 3],
    /// Rotation velocity in kilometers per UT1 second.
    pub velocity_km_s: [f64; 3],
}

/// Apparent direction and geometric light path from a terrestrial site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    /// Center or system barycenter observed.
    pub body: Body,
    /// Supplied pole coordinates, including the [PolarMotion::ZERO] approximation.
    pub polar_motion: PolarMotion,
    /// Geocentric station in GCRS axes. Rotation velocity uses UT1 seconds.
    pub station: Station,
    /// The solar deflection denominator was limited. The direction is
    /// model-sensitive near this alignment. This is not a visibility test.
    pub solar_deflection_limited: bool,
    /// Right ascension from the true equinox of date, in [0°, 360°).
    pub right_ascension_deg: f64,
    /// Declination above the true equator of date, in degrees.
    pub declination_deg: f64,
    /// East from north in [0°, 360°). Absent at geographic poles and
    /// when the horizontal component of the unit direction is below 1e−12.
    pub azimuth_deg: Option<f64>,
    /// Airless altitude above the geodetic horizon in degrees.
    pub altitude_deg: f64,
    /// Distance from station at reception to target at emission, in km.
    pub range_km: f64,
    /// One-way geometric light time, in seconds.
    pub light_time_seconds: f64,
}

struct Frame {
    station: Station,
    equatorial: [[f64; 3]; 3],
    terrestrial: [[f64; 3]; 3],
}

impl Epoch {
    /// Observe one target at this reception instant. Supply Earth rotation
    /// through [Epoch::new] and explicit pole coordinates here. Includes
    /// diurnal aberration and solar deflection, without refraction.
    pub fn observe(
        self,
        kernel: &De440s<'_>,
        body: Body,
        site: Site,
        polar_motion: PolarMotion,
    ) -> Result<Observation, Error> {
        let frame = self.frame(site, polar_motion)?;
        let [ray] = self.apparent_rays(Some(kernel), [body], Some(frame.station))?;
        let mut direction = [0.; 3];
        rxp(&frame.equatorial, &ray.direction, &mut direction);
        let (ra, dec) = c2s(&direction);
        rxp(&frame.terrestrial, &ray.direction, &mut direction);
        let (azimuth_deg, altitude_deg) = site.horizontal(direction);
        Ok(Observation {
            body,
            polar_motion,
            station: frame.station,
            solar_deflection_limited: ray.solar_deflection_limited,
            right_ascension_deg: wrap(ra.to_degrees()),
            declination_deg: dec.to_degrees(),
            azimuth_deg,
            altitude_deg,
            range_km: ray.range_km,
            light_time_seconds: ray.range_km / C,
        })
    }

    fn frame(self, site: Site, pole: PolarMotion) -> Result<Frame, Error> {
        if !(-180.0..=180.0).contains(&site.east_deg) {
            return Err(Error::InvalidLongitude);
        }
        if !(-90.0..=90.0).contains(&site.latitude_deg) {
            return Err(Error::InvalidLatitude);
        }
        if !(-100_000.0..=100_000.0).contains(&site.height_m) {
            return Err(Error::InvalidHeight);
        }
        pole.validate()?;
        let xp = pole.xp_arcsec * DAS2R;
        let yp = pole.yp_arcsec * DAS2R;
        let sp = sp00(self.midnight, self.tt);
        // GAST in pvtob gives equinox-based axes, matching the epoch's pn06.
        let mut pv = [[0.; 3]; 2];
        pvtob(
            site.east_deg.to_radians(),
            site.latitude_deg.to_radians(),
            site.height_m,
            xp,
            yp,
            sp,
            self.gast,
            &mut pv,
        );
        let (gamma, phi, psi, _) = pfw06(self.midnight, self.tt);
        let equatorial = fw2m(gamma, phi, psi + self.dpsi, self.tilt);
        let mut gcrs = [[0.; 3]; 2];
        trxpv(&equatorial, &pv, &mut gcrs);
        Ok(Frame {
            station: Station {
                position_km: sxp(0.001, &gcrs[0]),
                velocity_km_s: sxp(0.001, &gcrs[1]),
            },
            equatorial,
            terrestrial: c2teqx(&equatorial, self.gast, &pom00(xp, yp, sp)),
        })
    }
}

impl Site {
    fn horizontal(self, [x, y, z]: [f64; 3]) -> (Option<f64>, f64) {
        let (sl, cl) = self.east_deg.to_radians().sin_cos();
        let (sp, cp) = self.latitude_deg.to_radians().sin_cos();
        let meridian = cl * x + sl * y;
        let east = cl * y - sl * x;
        let north = cp * z - sp * meridian;
        let up = cp * meridian + sp * z;
        let horizontal = east.hypot(north);
        let azimuth = (self.latitude_deg.abs() < 90. && horizontal >= 1e-12)
            .then(|| wrap(east.atan2(north).to_degrees()));
        (azimuth, up.atan2(horizontal).to_degrees())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DateTime;

    const SITE: Site = Site {
        east_deg: 121.5,
        latitude_deg: 31.2,
        height_m: 3200.,
    };

    fn epoch() -> Epoch {
        let instant = DateTime::parse_from_rfc3339("2024-01-01T14:00:00Z").unwrap();
        Epoch::new(instant, 0.008615642, 69.175384358).unwrap()
    }

    #[test]
    fn station_and_rotations_against_erfa() {
        // CIO-based reduction and equinox matrix reproduced in docs/observer.md.
        let frame = epoch()
            .frame(
                SITE,
                PolarMotion {
                    xp_arcsec: 0.25,
                    yp_arcsec: -0.37,
                },
            )
            .unwrap();
        let compare = |actual: [f64; 3], reference: [f64; 3], tolerance: f64| {
            for (a, b) in actual.into_iter().zip(reference) {
                assert!((a - b).abs() < tolerance, "{a} vs {b}");
            }
        };
        compare(
            frame.station.position_km,
            [1703.10634215045, 5193.63130696610, 3282.42680378050],
            1e-9,
        );
        compare(
            frame.station.velocity_km_s,
            [-0.378716663698301, 0.123636438131849, 0.000875168352871],
            1e-13,
        );
        let equatorial = [
            [0.999983031212169, -0.005343058256262, -0.002321425465472],
            [0.005342967326264, 0.999985725218980, -0.000045369835030],
            [0.002321634741304, 0.000032965764746, 0.999997304459060],
        ];
        let terrestrial = [
            [0.648385415630745, -0.761310820447287, -0.001479008865804],
            [0.761308723708642, 0.648387101659900, -0.001787066364968],
            [0.002319483232335, 0.000032725415831, 0.999997309459672],
        ];
        for i in 0..3 {
            compare(frame.equatorial[i], equatorial[i], 1e-13);
            compare(frame.terrestrial[i], terrestrial[i], 1e-13);
        }
    }

    #[test]
    fn azimuth_at_and_near_singularities() {
        // At the Greenwich equator the ITRS axes point up, east and north.
        let site = Site {
            east_deg: 0.,
            latitude_deg: 0.,
            height_m: 0.,
        };
        assert_eq!(site.horizontal([0., 1., 0.]), (Some(90.), 0.));
        assert_eq!(site.horizontal([0., -1., 0.]), (Some(270.), 0.));
        for sign in [-1., 1.] {
            assert_eq!(site.horizontal([sign, 0., 0.]), (None, sign * 90.));
            assert_eq!(site.horizontal([sign, 1e-13, 0.]).0, None);
            assert_eq!(site.horizontal([sign, 1e-11, 0.]).0, Some(90.));
            let pole = Site {
                latitude_deg: sign * 90.,
                ..site
            };
            assert_eq!(pole.horizontal([0., 1., 0.]), (None, 0.));
        }
    }

    #[test]
    fn station_input_limits() {
        let epoch = epoch();
        let frame = |site| epoch.frame(site, PolarMotion::ZERO).err();
        for x in [f64::NAN, f64::INFINITY, -1.01, 1.01] {
            assert_eq!(
                frame(Site {
                    east_deg: x * 180.,
                    ..SITE
                }),
                Some(Error::InvalidLongitude)
            );
            assert_eq!(
                frame(Site {
                    latitude_deg: x * 90.,
                    ..SITE
                }),
                Some(Error::InvalidLatitude)
            );
            assert_eq!(
                frame(Site {
                    height_m: x * 100_000.,
                    ..SITE
                }),
                Some(Error::InvalidHeight)
            );
            for (xp_arcsec, yp_arcsec) in [(x * 10., 0.), (0., x * 10.)] {
                assert_eq!(
                    epoch
                        .frame(
                            SITE,
                            PolarMotion {
                                xp_arcsec,
                                yp_arcsec
                            }
                        )
                        .err(),
                    Some(Error::InvalidPolarMotion)
                );
            }
        }
    }
}
