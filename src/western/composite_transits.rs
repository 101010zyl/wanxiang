use super::{Aspect, Composite, Placement, major_aspect, transits::contacts};
use crate::{
    Error,
    astro::{Body, De440s, LongitudeEvent, TT_RANGE, epoch_at},
};

/// One fixed direction in a midpoint composite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositePoint {
    /// Shorter-arc midpoint for this body.
    Body(Body),
    /// Eastern horizon point.
    Ascendant,
    /// Opposite the Ascendant.
    Descendant,
    /// Midpoint of the natal meridians.
    Midheaven,
    /// Opposite the Midheaven.
    ImumCoeli,
}

/// An exact transit or possible tangency to a composite point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompositeTransit {
    /// Fixed composite body or axis.
    pub point: CompositePoint,
    /// Major aspect in degrees.
    pub angle_deg: u16,
    /// TT contact and sense of motion.
    pub event: LongitudeEvent,
}

/// Moving body within orb of a composite point at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitAspect {
    /// Transiting planet.
    pub moving: Body,
    /// Fixed composite direction.
    pub point: CompositePoint,
    /// Angle, orb and phase of the contact.
    pub aspect: Aspect,
}

/// Sky at a target TT instant placed in the fixed composite houses.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitChart {
    /// Ten moving points with their signs and composite houses.
    pub bodies: Vec<Placement>,
    /// In moving body order, then composite body and axis order.
    pub aspects: Vec<TransitAspect>,
}

impl Composite {
    fn points(&self) -> impl Iterator<Item = (CompositePoint, f64)> {
        use CompositePoint::*;
        let a = self.axes;
        self.bodies
            .iter()
            .map(|p| (Body(p.body), p.tropical_deg))
            .chain([
                (Ascendant, a.ascendant),
                (Descendant, a.descendant),
                (Midheaven, a.midheaven),
                (ImumCoeli, a.imum_coeli),
            ])
    }

    /// Search one body's passages in TT seconds from J2000, over
    /// `[start, end)` as in [De440s::tropical_events]. Keep all labels.
    pub fn transits(
        &self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
    ) -> Result<Vec<CompositeTransit>, Error> {
        contacts(
            self.points(),
            |targets| kernel.tropical_events(moving, start, end, targets),
            |point, angle_deg, event| CompositeTransit {
                point,
                angle_deg,
                event,
            },
        )
    }

    /// Compare each moving body to all ten midpoints and four axes.
    /// The TT target must be in 1900–2052, using [major_aspect] orb limits.
    pub fn transit_chart(
        &self,
        kernel: &De440s<'_>,
        target: f64,
        orb_deg: f64,
    ) -> Result<TransitChart, Error> {
        if !TT_RANGE.contains(&target) {
            return Err(Error::InvalidEventSearch);
        }
        let planets = epoch_at(target)?.planets(kernel)?;
        let mut bodies = Vec::with_capacity(planets.len());
        let mut aspects = Vec::new();
        for planet in planets {
            let lon = planet.position.tropical_deg;
            bodies.push(Placement::new(planet, &self.houses)?);
            for (point, fixed) in self.points() {
                if let Some(aspect) =
                    major_aspect(lon, planet.tropical_deg_per_day, fixed, 0., orb_deg)?
                {
                    aspects.push(TransitAspect {
                        moving: planet.body,
                        point,
                        aspect,
                    });
                }
            }
        }
        Ok(TransitChart { bodies, aspects })
    }
}
