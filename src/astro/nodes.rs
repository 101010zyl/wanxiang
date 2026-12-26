//! Wanxiang uses the licensed SOFA-derived lunar argument and rotations
//! in unmodified sofars 0.6.3. SOFA does not provide or endorse Wanxiang.
//! See bindings/NOTICE-SOFARS.txt.

use super::{
    Body, De440s, Epoch, Motion, Position,
    luminaries::{EARTH, motion, rate},
    wrap,
};
use crate::Error;
use sofars::{
    consts::{DJ00, DJC},
    coords::ecm06,
    fundargs::faom03,
    vm::{pvmpv, pxp, rxp},
};

/// Opposite lunar nodes on the ecliptic of date. Both share the same
/// signed rates, sampled at ±60 TT seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarNodes {
    /// Northward crossing (Rahu).
    pub ascending: Position,
    /// Southward crossing (Ketu).
    pub descending: Position,
    /// Signed change in tropical longitude per TT day.
    pub tropical_deg_per_day: f64,
    /// Signed change in Lahiri longitude per TT day.
    pub lahiri_deg_per_day: f64,
}

impl LunarNodes {
    fn new(ascending: Position, before: Position, after: Position) -> Self {
        Self {
            ascending,
            descending: Position {
                tropical_deg: wrap(ascending.tropical_deg + 180.0),
                lahiri_deg: wrap(ascending.lahiri_deg + 180.0),
                latitude_deg: 0.0,
            },
            tropical_deg_per_day: rate(before.tropical_deg, after.tropical_deg),
            lahiri_deg_per_day: rate(before.lahiri_deg, after.lahiri_deg),
        }
    }

    /// Classify the tropical rate.
    pub fn tropical_motion(self) -> Motion {
        motion(self.tropical_deg_per_day)
    }

    /// Classify the Lahiri rate.
    pub fn lahiri_motion(self) -> Motion {
        motion(self.lahiri_deg_per_day)
    }
}

impl Epoch {
    /// Mean lunar nodes from the IERS 2003 longitude argument at TT,
    /// expressed relative to the true equinox of date.
    pub fn mean_nodes(self) -> LunarNodes {
        let node = |epoch: Epoch| {
            let t = ((epoch.midnight - DJ00) + epoch.tt) / DJC;
            epoch.ascending_node(faom03(t))
        };
        let [before, after] = self.motion_epochs();
        LunarNodes::new(node(self), node(before), node(after))
    }

    /// True (osculating) lunar nodes from simultaneous geometric Moon
    /// and Earth states in the verified DE440s kernel.
    pub fn true_nodes(self, kernel: &De440s<'_>) -> Result<LunarNodes, Error> {
        let node = |epoch: Epoch| -> Result<Position, Error> {
            let et = epoch.tdb_seconds();
            // Cancel the common Earth–Moon barycenter before rounding the two states.
            let moon = kernel.state_from(Body::Moon as i32, 3, et)?;
            let earth = kernel.state_from(EARTH, 3, et)?;
            let [r, v] = pvmpv(&moon, &earth);
            // Form the orbit normal in inertial axes before rotating to the ecliptic.
            let mut h = [0.0; 3];
            rxp(&ecm06(epoch.midnight, epoch.tt), &pxp(&r, &v), &mut h);
            // Ecliptic north × h points to the ascending crossing.
            Ok(epoch.ascending_node(h[0].atan2(-h[1])))
        };
        let [before, after] = self.motion_epochs();
        Ok(LunarNodes::new(node(self)?, node(before)?, node(after)?))
    }

    fn ascending_node(self, longitude: f64) -> Position {
        let tropical_deg = wrap((longitude + self.dpsi).to_degrees());
        Position {
            tropical_deg,
            lahiri_deg: wrap(tropical_deg - self.lahiri_deg()),
            latitude_deg: 0.0,
        }
    }
}
