//! Lahiri natal charts, divisional placements and full graha drishti.

mod ashtakavarga;
mod bhava;
mod kala;
mod nakshatra;
mod shadbala;
mod strength;
mod transits;
mod varga;
mod vimshottari;
mod yogas;
use crate::{
    Error,
    astro::{Axes, Body, De440s, Epoch, LunarNodes, Planet},
};
pub use ashtakavarga::{Ashtakavarga, Bhinnashtakavarga};
pub use bhava::BhavaBala;
pub use kala::KalaBala;
pub use nakshatra::Nakshatra;
pub use shadbala::{PlanetStrength, Shadbala, SthanaBala};
pub use strength::{DivisionScore, Vimsopaka};
pub use transits::{Ingress, Transits};
pub use varga::{Division, Varga};
pub use vimshottari::{DashaLord, DashaPeriod, DashaYear, Mahadasha, vimshottari};

pub use yogas::{Yoga, YogaMatch};

// Classical rulers of the twelve one-based signs.
fn sign_lord(sign: u8) -> Body {
    use Body::*;
    match sign {
        1 | 8 => Mars,
        2 | 7 => Venus,
        3 | 6 => Mercury,
        4 => Moon,
        5 => Sun,
        9 | 12 => Jupiter,
        10 | 11 => Saturn,
        _ => unreachable!(),
    }
}

// Zero-based index across the zodiac for `factor` equal parts per sign.
fn equal_part(degrees: f64, factor: u8) -> Option<u16> {
    if !(0.0..360.0).contains(&degrees) {
        return None;
    }
    // Scaling can round across a boundary. Compare in degrees at the nearest edge.
    let factor = f64::from(factor);
    let k = (degrees * factor / 30.0).round() as u16;
    let edge = f64::from(k) * 30.0 / factor;
    Some(if degrees < edge { k - 1 } else { k })
}

/// Which lunar orbit to use for both Rahu and Ketu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeModel {
    /// IERS 2003 mean lunar node.
    Mean,
    /// Osculating lunar plane from DE440s.
    True,
}

/// One sidereal direction in the birth chart and its navamsha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    /// Mansion and quarter of the original longitude.
    pub nakshatra: Nakshatra,
    /// D1 sign, Aries = 1.
    pub d1_sign: u8,
    /// Whole-sign house from the D1 ascendant.
    pub d1_house: u8,
    /// D9 sign, Aries = 1.
    pub d9_sign: u8,
    /// Whole-sign house from the D9 ascendant.
    pub d9_house: u8,
}

impl Placement {
    /// Count each division from its own rising sign.
    pub fn new(nakshatra: Nakshatra, ascendant: Nakshatra) -> Self {
        Self {
            nakshatra,
            d1_sign: nakshatra.rashi(),
            d1_house: nakshatra.rashi_house(ascendant),
            d9_sign: nakshatra.navamsha(),
            d9_house: nakshatra.navamsha_house(ascendant),
        }
    }
}

/// One of the seven classical bodies and its sidereal placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Graha {
    /// Apparent position and motion at birth.
    pub planet: Planet,
    /// D1 and D9 from the Lahiri longitude.
    pub placement: Placement,
}

/// A Lahiri chart with seven classical bodies and the lunar nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// Lahiri angles at the site.
    pub axes: Axes,
    /// Rising point, in house 1 of each division.
    pub ascendant: Placement,
    /// Both node positions and their shared motion.
    pub nodes: LunarNodes,
    /// Ascending node.
    pub rahu: Placement,
    /// Descending node.
    pub ketu: Placement,
    bodies: Vec<Graha>,
}

impl Chart {
    /// Build a chart from a resolved instant, east longitude and geodetic
    /// latitude in degrees. Use the selected node model for both divisions.
    pub fn new(
        epoch: Epoch,
        kernel: &De440s<'_>,
        longitude: f64,
        latitude: f64,
        model: NodeModel,
    ) -> Result<Self, Error> {
        let axes = epoch.lahiri_axes(longitude, latitude)?;
        let asc = Nakshatra::from_sidereal(axes.ascendant).ok_or(Error::InvalidLongitude)?;
        let place = |deg| {
            Nakshatra::from_sidereal(deg)
                .map(|n| Placement::new(n, asc))
                .ok_or(Error::InvalidLongitude)
        };
        let mut bodies = Vec::with_capacity(7);
        for planet in epoch
            .planets(kernel)?
            .into_iter()
            .filter(|p| p.body.is_classical())
        {
            bodies.push(Graha {
                planet,
                placement: place(planet.position.lahiri_deg)?,
            });
        }
        let nodes = match model {
            NodeModel::Mean => epoch.mean_nodes(),
            NodeModel::True => epoch.true_nodes(kernel)?,
        };
        Ok(Self {
            axes,
            ascendant: Placement::new(asc, asc),
            nodes,
            rahu: place(nodes.ascending.lahiri_deg)?,
            ketu: place(nodes.descending.lahiri_deg)?,
            bodies,
        })
    }

    /// Classical bodies in [Epoch::planets] order.
    pub fn bodies(&self) -> &[Graha] {
        &self.bodies
    }

    /// Look up a classical body by identity. Outer planets give `None`.
    pub fn placement(&self, body: Body) -> Option<&Graha> {
        self.bodies.iter().find(|p| p.planet.body == body)
    }

    /// Full D1 targets of this body. Outer planets cast none.
    pub fn graha_drishti(&self, body: Body) -> impl Iterator<Item = Drishti> {
        self.placement(body)
            .into_iter()
            .flat_map(move |p| body.graha_drishti(p.placement.nakshatra, self.ascendant.nakshatra))
    }
}

/// One full graha drishti from a classical body to a D1 sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drishti {
    /// Count forward with the source as 1.
    pub count: u8,
    /// Target sign, from Aries (1) to Pisces (12).
    pub sign: u8,
    /// Target whole-sign house from the D1 ascendant.
    pub house: u8,
}

impl Body {
    /// Full sign-based aspects of the seven classical bodies. Pass the
    /// body's and ascendant's sidereal placements. Outer planets cast none.
    pub fn graha_drishti(self, from: Nakshatra, asc: Nakshatra) -> impl Iterator<Item = Drishti> {
        let counts: &[u8] = match self {
            Self::Sun | Self::Moon | Self::Mercury | Self::Venus => &[7],
            Self::Mars => &[4, 7, 8],
            Self::Jupiter => &[5, 7, 9],
            Self::Saturn => &[3, 7, 10],
            Self::Uranus | Self::Neptune | Self::Pluto => &[],
        };
        counts.iter().map(move |&count| Drishti {
            count,
            sign: (from.rashi() + count - 2) % 12 + 1,
            house: (from.rashi_house(asc) + count - 2) % 12 + 1,
        })
    }
}
