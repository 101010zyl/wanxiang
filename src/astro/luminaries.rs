//! Wanxiang uses the licensed IAU SOFA-derived routines in unmodified
//! sofars 0.6.3 for the optional analytical states, solar deflection,
//! aberration and rotation. The state selection and light-time solve are
//! ours. SOFA does not provide or endorse Wanxiang. See bindings/NOTICE-SOFARS.txt.

use super::{De440s, Epoch, wrap};
use crate::Error;
use sofars::{
    astro::{ab, ld},
    consts::{CMPS, DAU, DAYSEC, DJ00},
    coords::ecm06,
    eph::{epv00, moon98},
    vm::{pdp, pmp, pn, ppp, rxp, sxp},
};

const AU_KM: f64 = DAU / 1000.0;
const C: f64 = CMPS / 1000.0;
const EARTH: i32 = 399;
const SUN: i32 = 10;
const MOON: i32 = 301;

/// Apparent direction from Earth's center on the ecliptic of date.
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

impl Epoch {
    /// Compute both directions with a verified kernel, or use the approximate
    /// EPV00/Moon98 model for `None`. A local date at the start of 1900 may
    /// place emission outside EPV00. In that case use DE440s.
    pub fn luminaries(self, kernel: Option<&De440s<'_>>) -> Result<Luminaries, Error> {
        let et = self.tdb_seconds();
        let tt = ((self.midnight - DJ00) + self.tt) * DAYSEC;
        let state = |body, t| match kernel {
            Some(spk) => spk.state(body, t),
            None => analytic(body, t, et - tt),
        };
        let [observer, velocity] = state(EARTH, et)?;
        let sun = state(SUN, et)?[0];
        let (distance, earth_dir) = pn(&pmp(&observer, &sun));
        let v = sxp(1.0 / C, &velocity);
        let bm1 = (1.0 - pdp(&v, &v)).sqrt();
        let rotation = ecm06(self.midnight, self.tt);
        let offset = self.lahiri_deg();
        let position = |body| -> Result<Position, Error> {
            let mut delay = 0.0;
            let mut ray = [0.0; 3];
            for _ in 0..5 {
                let emission = et - delay;
                let [r, speed] = state(body, emission)?;
                // Preserve the emission fraction lost when subtracting delay from a large epoch.
                let remainder = (et - emission) - delay;
                ray = ppp(&pmp(&r, &observer), &sxp(remainder, &speed));
                let next = sofars::vm::pm(ray) / C;
                if (next - delay).abs() < 1e-9 {
                    break;
                }
                delay = next;
            }
            let mut direction = pn(&ray).1;
            let au = distance / AU_KM;
            if body != SUN {
                let from_sun = pn(&ppp(&pmp(&observer, &sun), &ray)).1;
                direction = ld(1.0, direction, from_sun, earth_dir, au, 1e-6);
            }
            let apparent = ab(&direction, &v, au, bm1);
            let mut ecliptic = [0.0; 3];
            rxp(&rotation, &apparent, &mut ecliptic);
            let [x, y, z] = ecliptic;
            let tropical_deg = wrap((y.atan2(x) + self.dpsi).to_degrees());
            Ok(Position {
                tropical_deg,
                lahiri_deg: wrap(tropical_deg - offset),
                latitude_deg: z.atan2(x.hypot(y)).to_degrees(),
            })
        };
        Ok(Luminaries {
            sun: position(SUN)?,
            moon: position(MOON)?,
        })
    }
}

// Barycentric km and km/s, matching the units of the SPK segments.
fn analytic(body: i32, et: f64, tdb_minus_tt: f64) -> Result<[[f64; 3]; 2], Error> {
    let (helio, earth) = epv00(DJ00, et / DAYSEC).ok_or(Error::OutsideEphemeris)?;
    let pv = match body {
        EARTH => earth,
        SUN => [pmp(&earth[0], &helio[0]), pmp(&earth[1], &helio[1])],
        MOON => {
            let moon = moon98(DJ00, (et - tdb_minus_tt) / DAYSEC);
            [ppp(&earth[0], &moon[0]), ppp(&earth[1], &moon[1])]
        }
        _ => return Err(Error::InvalidEphemeris),
    };
    Ok([sxp(AU_KM, &pv[0]), sxp(AU_KM / DAYSEC, &pv[1])])
}
