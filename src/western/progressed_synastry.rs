use super::{
    AngleMethod, AspectPair, Birth, HouseSystem, Houses, Overlay, ProgressedHouses,
    ProgressionMethod, Progressions,
};
use crate::{Error, astro::De440s};

/// One person's natal and progressed geometry at a chosen target TT.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressedChart {
    /// Common target time in TT seconds since J2000.
    pub target_tt_seconds: f64,
    /// Natal and moving positions at this person's own progressed epoch.
    pub positions: Progressions,
    /// Progressed angles and cusps.
    pub houses: ProgressedHouses,
    natal_houses: Houses,
}

/// A progressed chart compared with another person's natal or progressed chart.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressedSynastry {
    /// Each progressing body against the other person's ten bodies.
    pub aspects: Vec<AspectPair>,
    /// Reciprocal houses, using the same two charts as the aspects.
    pub overlays: Vec<Overlay>,
}

impl Birth {
    /// Compute positions and both house grids for progressed synastry.
    /// Each person uses their own age, site and [Progressions] clock.
    pub fn progressed_chart(
        self,
        kernel: &De440s<'_>,
        target: f64,
        method: ProgressionMethod,
        system: HouseSystem,
        angles: AngleMethod,
    ) -> Result<ProgressedChart, Error> {
        let positions = self.epoch.western_progressions(kernel, target, method)?;
        let natal_houses = self.epoch.houses(self.longitude, self.latitude, system)?;
        let houses = self.epoch.progressed_houses(
            kernel,
            target,
            self.longitude,
            self.latitude,
            system,
            angles,
        )?;
        Ok(ProgressedChart {
            target_tt_seconds: target,
            positions,
            houses,
            natal_houses,
        })
    }
}

impl ProgressedChart {
    /// This person's moving positions against the other person's fixed natal ones.
    pub fn to_natal(&self, other: &Self, orb_deg: f64) -> Result<ProgressedSynastry, Error> {
        self.compare(other, false, orb_deg)
    }

    /// Both sets of moving positions at the same target TT. Use the
    /// difference of the two speeds to determine each aspect's phase.
    pub fn to_progressed(&self, other: &Self, orb_deg: f64) -> Result<ProgressedSynastry, Error> {
        if self.target_tt_seconds != other.target_tt_seconds {
            return Err(Error::InvalidEventSearch);
        }
        self.compare(other, true, orb_deg)
    }

    fn compare(&self, other: &Self, both: bool, orb_deg: f64) -> Result<ProgressedSynastry, Error> {
        let aspects = self
            .positions
            .cross_aspects(&other.positions, both, orb_deg)?;
        let mut overlays = Vec::with_capacity(10);
        for (a, b) in self.positions.bodies.iter().zip(&other.positions.bodies) {
            let (lon, houses) = if both {
                (b.tropical_deg, &other.houses.houses)
            } else {
                (b.natal_deg, &other.natal_houses)
            };
            overlays.push(Overlay::new(
                a.body,
                a.tropical_deg,
                &self.houses.houses,
                lon,
                houses,
            )?);
        }
        Ok(ProgressedSynastry { aspects, overlays })
    }
}
