//! Tropical natal houses, major aspects, transits and progressions.

mod aspects;
mod composite_transits;
mod davison;
mod houses;
mod progressed_synastry;
mod progressions;
mod relationships;
mod transits;
use crate::{
    Error,
    astro::{Axes, Body, De440s, Epoch, Planet, zodiac_sign},
};
pub use aspects::{Aspect, AspectPhase, major_aspect};
pub use composite_transits::{CompositePoint, CompositeTransit, TransitAspect, TransitChart};
pub use davison::{Birth, Davison, DavisonMethod};
pub use houses::{HouseSystem, Houses};
pub use progressed_synastry::{ProgressedChart, ProgressedSynastry};
pub use progressions::{
    AngleMethod, PROGRESSION_YEAR_DAYS, ProgressedBody, ProgressedHouses, ProgressionEvent,
    ProgressionMethod, Progressions,
};
pub use relationships::{
    Composite, CompositeBody, CompositeHouses, Overlay, StaticAspect, Synastry,
};
pub use transits::Transit;

/// One body's tropical sign and house.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Apparent position and motion at birth.
    pub planet: Planet,
    /// Aries (1) through Pisces (12).
    pub sign: u8,
    /// House numbered from 1 to 12 in the selected system.
    pub house: u8,
}

impl Placement {
    fn new(planet: Planet, houses: &Houses) -> Result<Self, Error> {
        let deg = planet.position.tropical_deg;
        Ok(Self {
            planet,
            sign: zodiac_sign(deg).ok_or(Error::InvalidLongitude)?,
            house: houses.house_of(deg).ok_or(Error::UndefinedHouses)?,
        })
    }
}

/// One pair within the requested orb, in the order specified by the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AspectPair {
    /// First body in chart order.
    pub a: Body,
    /// Second body in chart order.
    pub b: Body,
    /// Angle, distance from exactness and local trend.
    pub aspect: Aspect,
}

/// Ten geocentric directions placed in local tropical houses.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// Tropical angles at the site.
    pub axes: Axes,
    /// Tropical house cusps.
    pub houses: Houses,
    bodies: Vec<Placement>,
}

impl Chart {
    /// Build a chart from a resolved instant, east longitude and geodetic
    /// latitude in degrees. Propagate [Epoch::houses] errors without fallback.
    pub fn new(
        epoch: Epoch,
        kernel: &De440s<'_>,
        longitude: f64,
        latitude: f64,
        system: HouseSystem,
    ) -> Result<Self, Error> {
        let axes = epoch.axes(longitude, latitude)?;
        let houses = epoch.houses(longitude, latitude, system)?;
        let planets = epoch.planets(kernel)?;
        let mut bodies = Vec::with_capacity(planets.len());
        for planet in planets {
            bodies.push(Placement::new(planet, &houses)?);
        }
        Ok(Self {
            axes,
            houses,
            bodies,
        })
    }

    /// All ten bodies in [Epoch::planets] order.
    pub fn bodies(&self) -> &[Placement] {
        &self.bodies
    }

    /// Look up a body by identity.
    pub fn placement(&self, body: Body) -> Option<&Placement> {
        self.bodies.iter().find(|p| p.planet.body == body)
    }

    /// Major tropical aspects in chart order, each pair once. The inclusive
    /// maximum orb is in degrees from 0 to 10, as in [major_aspect].
    pub fn aspects(&self, orb_deg: f64) -> Result<Vec<AspectPair>, Error> {
        let mut hits = Vec::new();
        for (i, first) in self.bodies.iter().enumerate() {
            let a = first.planet;
            for second in &self.bodies[i + 1..] {
                let b = second.planet;
                if let Some(aspect) = major_aspect(
                    a.position.tropical_deg,
                    a.tropical_deg_per_day,
                    b.position.tropical_deg,
                    b.tropical_deg_per_day,
                    orb_deg,
                )? {
                    hits.push(AspectPair {
                        a: a.body,
                        b: b.body,
                        aspect,
                    });
                }
            }
        }
        Ok(hits)
    }
}
