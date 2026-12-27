//! Wanxiang uses the licensed IAU SOFA-derived routines in unmodified
//! sofars 0.6.3 for the optional analytical states, solar deflection,
//! aberration and rotation. The state selection and light-time solve are
//! ours. SOFA does not provide or endorse Wanxiang. See bindings/NOTICE-SOFARS.txt.

use super::{De440s, Epoch, Station, wrap};
use crate::Error;
use sofars::{
    astro::{ab, ld},
    consts::{CMPS, DAU, DAYSEC, DJ00},
    coords::ecm06,
    eph::{epv00, moon98},
    vm::{pdp, pmp, pn, ppp, rxp, sxp},
};

const AU_KM: f64 = DAU / 1000.0;
pub(super) const C: f64 = CMPS / 1000.0;
pub(super) const EARTH: i32 = 399;
/// DE440s targets. Discriminants are NAIF identifiers.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Sun center.
    Sun = 10,
    /// Moon center.
    Moon = 301,
    /// Mercury center.
    Mercury = 199,
    /// Venus center.
    Venus = 299,
    /// Mars system barycenter.
    Mars = 4,
    /// Jupiter system barycenter.
    Jupiter = 5,
    /// Saturn system barycenter.
    Saturn = 6,
    /// Uranus system barycenter.
    Uranus = 7,
    /// Neptune system barycenter.
    Neptune = 8,
    /// Pluto system barycenter.
    Pluto = 9,
}

impl Body {
    /// The two luminaries and five naked-eye planets through Saturn.
    pub const fn is_classical(self) -> bool {
        matches!(
            self,
            Self::Sun
                | Self::Moon
                | Self::Mercury
                | Self::Venus
                | Self::Mars
                | Self::Jupiter
                | Self::Saturn
        )
    }
}

pub(crate) const BODIES: [Body; 10] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
    Body::Pluto,
];

/// Longitude motion in one zodiac, with a dead band near a station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Increasing longitude.
    Direct,
    /// Decreasing longitude.
    Retrograde,
    /// Within 0.00001° per day of zero. This does not locate a station.
    Unresolved,
}

pub(crate) fn motion(rate: f64) -> Motion {
    if rate > 1e-5 {
        Motion::Direct
    } else if rate < -1e-5 {
        Motion::Retrograde
    } else {
        Motion::Unresolved
    }
}

/// One of the ten targets in [Epoch::planets].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    /// Center or system barycenter used for this direction.
    pub body: Body,
    /// Apparent direction at reception.
    pub position: Position,
    /// Signed change in tropical longitude per TT day.
    pub tropical_deg_per_day: f64,
    /// Signed change in Lahiri longitude per TT day.
    pub lahiri_deg_per_day: f64,
    /// Within 0.30° of the Sun, excluding the Sun itself. A model sensitivity flag.
    pub near_sun: bool,
}

impl Planet {
    /// Classify the tropical rate.
    pub fn tropical_motion(self) -> Motion {
        motion(self.tropical_deg_per_day)
    }

    /// Classify the Lahiri rate.
    pub fn lahiri_motion(self) -> Motion {
        motion(self.lahiri_deg_per_day)
    }
}

/// Geocentric direction on the ecliptic of date.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    /// True tropical longitude in [0°, 360°).
    pub tropical_deg: f64,
    /// Longitude on the same ecliptic measured from the Lahiri origin.
    pub lahiri_deg: f64,
    /// Signed ecliptic latitude, positive towards ecliptic north.
    pub latitude_deg: f64,
}

/// Geocentric apparent Sun and Moon positions at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Luminaries {
    /// Sun center.
    pub sun: Position,
    /// Moon center.
    pub moon: Position,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Ray {
    pub solar_deflection_limited: bool,
    pub direction: [f64; 3],
    pub range_km: f64,
}

impl Epoch {
    /// Compute both directions with a verified kernel, or use the approximate
    /// EPV00/Moon98 model for `None`. A local date at the start of 1900 may
    /// place emission outside EPV00. In that case use DE440s.
    pub fn luminaries(self, kernel: Option<&De440s<'_>>) -> Result<Luminaries, Error> {
        let [sun, moon] = self.directions(kernel, [Body::Sun, Body::Moon])?;
        Ok(Luminaries { sun, moon })
    }

    /// Geocentric Sun, Moon, Mercury, Venus and the Mars through Pluto
    /// systems, in that order. Difference complete apparent longitudes at
    /// ±60 TT seconds. Use the original DE440s file for all ten targets.
    pub fn planets(self, kernel: &De440s<'_>) -> Result<[Planet; 10], Error> {
        let positions = self.directions(Some(kernel), BODIES)?;
        let [before, after] = self.motion_epochs();
        let before = before.directions(Some(kernel), BODIES)?;
        let after = after.directions(Some(kernel), BODIES)?;
        Ok(std::array::from_fn(|i| {
            let a = before[i];
            let b = after[i];
            Planet {
                body: BODIES[i],
                position: positions[i],
                tropical_deg_per_day: rate(a.tropical_deg, b.tropical_deg),
                lahiri_deg_per_day: rate(a.lahiri_deg, b.lahiri_deg),
                near_sun: i != 0 && close_to_sun(positions[i], positions[0]),
            }
        }))
    }

    pub(crate) fn directions<const N: usize>(
        self,
        kernel: Option<&De440s<'_>>,
        bodies: [Body; N],
    ) -> Result<[Position; N], Error> {
        let rays = self.apparent_rays(kernel, bodies, None)?;
        let rotation = ecm06(self.midnight, self.tt);
        let offset = self.lahiri_deg();
        Ok(rays.map(|ray| {
            let mut ecliptic = [0.0; 3];
            rxp(&rotation, &ray.direction, &mut ecliptic);
            let [x, y, z] = ecliptic;
            let tropical_deg = wrap((y.atan2(x) + self.dpsi).to_degrees());
            Position {
                tropical_deg,
                lahiri_deg: wrap(tropical_deg - offset),
                latitude_deg: z.atan2(x.hypot(y)).to_degrees(),
            }
        }))
    }

    pub(super) fn apparent_rays<const N: usize>(
        self,
        kernel: Option<&De440s<'_>>,
        bodies: [Body; N],
        station: Option<Station>,
    ) -> Result<[Ray; N], Error> {
        let et = self.tdb_seconds();
        let tt = ((self.midnight - DJ00) + self.tt) * DAYSEC;
        let state = |body, t| match kernel {
            Some(spk) => spk.state(body, t),
            None => analytic(body, t, et - tt),
        };
        let [mut observer, mut velocity] = state(EARTH, et)?;
        if let Some(site) = station {
            observer = ppp(&observer, &site.position_km);
            velocity = ppp(&velocity, &site.velocity_km_s);
        }
        let sun = state(Body::Sun as i32, et)?[0];
        let (distance, observer_dir) = pn(&pmp(&observer, &sun));
        let v = sxp(1.0 / C, &velocity);
        let bm1 = (1.0 - pdp(&v, &v)).sqrt();
        let mut rays = [Ray::default(); N];
        for (out, body) in rays.iter_mut().zip(bodies) {
            let mut delay = 0.0;
            let mut ray = [0.0; 3];
            for _ in 0..5 {
                let emission = et - delay;
                let [r, speed] = state(body as i32, emission)?;
                // Preserve the emission fraction lost when subtracting delay from a large epoch.
                let remainder = (et - emission) - delay;
                ray = ppp(&pmp(&r, &observer), &sxp(remainder, &speed));
                let next = sofars::vm::pm(ray) / C;
                if (next - delay).abs() < 1e-9 {
                    break;
                }
                delay = next;
            }
            let (range_km, mut direction) = pn(&ray);
            let au = distance / AU_KM;
            let mut solar_deflection_limited = false;
            if body != Body::Sun {
                const LIMIT: f64 = 1e-6;
                let from_sun = pn(&ppp(&pmp(&observer, &sun), &ray)).1;
                // Track the same denominator as sofars::astro::ld before its floor.
                solar_deflection_limited = pdp(&from_sun, &ppp(&from_sun, &observer_dir)) < LIMIT;
                direction = ld(1.0, direction, from_sun, observer_dir, au, LIMIT);
            }
            *out = Ray {
                solar_deflection_limited,
                direction: ab(&direction, &v, au, bm1),
                range_km,
            };
        }
        Ok(rays)
    }
}

pub(super) fn rate(before: f64, after: f64) -> f64 {
    let delta = after - before;
    (delta - 360.0 * (delta / 360.0).round()) * (DAYSEC / 120.0)
}

fn close_to_sun(p: Position, sun: Position) -> bool {
    let (s, c) = p.latitude_deg.to_radians().sin_cos();
    let (ss, cs) = sun.latitude_deg.to_radians().sin_cos();
    let delta = (p.tropical_deg - sun.tropical_deg).to_radians();
    s * ss + c * cs * delta.cos() >= 0.30_f64.to_radians().cos()
}

// Barycentric km and km/s, matching the units of the SPK segments.
fn analytic(body: i32, et: f64, tdb_minus_tt: f64) -> Result<[[f64; 3]; 2], Error> {
    let (helio, earth) = epv00(DJ00, et / DAYSEC).ok_or(Error::OutsideEphemeris)?;
    let pv = match body {
        EARTH => earth,
        id if id == Body::Sun as i32 => [pmp(&earth[0], &helio[0]), pmp(&earth[1], &helio[1])],
        id if id == Body::Moon as i32 => {
            let moon = moon98(DJ00, (et - tdb_minus_tt) / DAYSEC);
            [ppp(&earth[0], &moon[0]), ppp(&earth[1], &moon[1])]
        }
        _ => return Err(Error::InvalidEphemeris),
    };
    Ok([sxp(AU_KM, &pv[0]), sxp(AU_KM / DAYSEC, &pv[1])])
}

impl Epoch {
    // IERS fundamental arguments referred to the chart's sidereal origin.
    // Return the mean Sun, Mercury, Venus, Mars, Jupiter and Saturn, in order.
    pub(crate) fn mean_longitudes(self) -> [f64; 6] {
        use sofars::fundargs::{fae03, faju03, fama03, fame03, fapa03, fasa03, fave03};
        let t = self.tt_seconds() / (36525. * 86400.);
        let shift = (fapa03(t) + self.dpsi).to_degrees() - self.lahiri_deg();
        [
            fae03(t) + std::f64::consts::PI,
            fame03(t),
            fave03(t),
            fama03(t),
            faju03(t),
            fasa03(t),
        ]
        .map(|x| super::wrap(x.to_degrees() + shift))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_across_zero_and_near_a_station() {
        assert!((rate(359.999, 0.001) - 1.44).abs() < 1e-9);
        assert!((rate(0.001, 359.999) + 1.44).abs() < 1e-9);
        for speed in [0.0, 1e-5, -1e-5] {
            assert_eq!(motion(speed), Motion::Unresolved);
        }
        assert_eq!(motion(1e-5_f64.next_up()), Motion::Direct);
        assert_eq!(motion((-1e-5_f64).next_down()), Motion::Retrograde);
    }

    #[test]
    fn solar_proximity_uses_latitude_and_crosses_zero() {
        let p = |x, y| Position {
            tropical_deg: x,
            lahiri_deg: 0.0,
            latitude_deg: y,
        };
        let sun = p(0.1, 0.0);
        assert!(close_to_sun(p(359.9, 0.1), sun));
        assert!(!close_to_sun(p(359.9, 0.25), sun));
        assert!(!close_to_sun(p(0.1, 0.301), sun));
    }
}
