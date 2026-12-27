use super::{Chart, Houses, major_aspect};
use crate::{
    Error,
    astro::{Axes, Body, wrap, zodiac_sign},
};

/// Major aspect between two fixed longitudes, without a motion phase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticAspect {
    /// Body from the first chart, or earlier in composite chart order.
    pub a: Body,
    /// Body from the second chart, or later in composite chart order.
    pub b: Body,
    /// Exact angle in degrees (0, 60, 90, 120 or 180).
    pub angle_deg: u16,
    /// Absolute distance from that angle in degrees.
    pub orb_deg: f64,
}

/// Reciprocal house placements for one body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overlay {
    /// The same body in both charts.
    pub body: Body,
    /// First chart's body in the second chart's houses (1–12).
    pub a_in_b: u8,
    /// Second chart's body in the first chart's houses (1–12).
    pub b_in_a: u8,
}

impl Overlay {
    pub(super) fn new(body: Body, a: f64, ha: &Houses, b: f64, hb: &Houses) -> Result<Self, Error> {
        Ok(Self {
            body,
            a_in_b: hb.house_of(a).ok_or(Error::UndefinedHouses)?,
            b_in_a: ha.house_of(b).ok_or(Error::UndefinedHouses)?,
        })
    }
}

/// Compare two tropical natal charts without merging their positions.
#[derive(Clone, Debug, PartialEq)]
pub struct Synastry {
    /// Cross-chart hits ordered by the first chart, then the second.
    pub aspects: Vec<StaticAspect>,
    /// Ten pairs in [Chart::bodies] order.
    pub overlays: Vec<Overlay>,
}

/// House systems based on the composite Ascendant alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeHouses {
    /// Start house one at the midpoint Ascendant.
    Equal,
    /// Start house one at the beginning of its sign.
    WholeSign,
}

/// A midpoint between the two natal positions of one body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompositeBody {
    /// Identity in both charts.
    pub body: Body,
    /// Tropical midpoint in degrees in `[0, 360)`.
    pub tropical_deg: f64,
    /// Aries (1) through Pisces (12).
    pub sign: u8,
    /// House numbered 1–12.
    pub house: u8,
}

/// Midpoint chart without a corresponding physical instant or site.
#[derive(Clone, Debug, PartialEq)]
pub struct Composite {
    /// Independent Ascendant and Midheaven midpoints and their opposites.
    pub axes: Axes,
    /// Cusps based on the composite Ascendant.
    pub houses: Houses,
    /// Ten midpoints in [Chart::bodies] order.
    pub bodies: Vec<CompositeBody>,
    /// Each in-orb pair once, in chart order.
    pub aspects: Vec<StaticAspect>,
}

fn static_aspects<T>(
    first: &[T],
    other: Option<&[T]>,
    orb_deg: f64,
    point: impl Fn(&T) -> (Body, f64),
) -> Result<Vec<StaticAspect>, Error> {
    let mut hits = Vec::new();
    for (i, p) in first.iter().enumerate() {
        let (a, lon_a) = point(p);
        for q in other.unwrap_or(&first[i + 1..]) {
            let (b, lon_b) = point(q);
            if let Some(aspect) = major_aspect(lon_a, 0., lon_b, 0., orb_deg)? {
                hits.push(StaticAspect {
                    a,
                    b,
                    angle_deg: aspect.angle_deg,
                    orb_deg: aspect.orb_deg,
                });
            }
        }
    }
    Ok(hits)
}

fn midpoint(a: f64, b: f64) -> Result<f64, Error> {
    if !(0.0..360.0).contains(&a) || !(0.0..360.0).contains(&b) {
        return Err(Error::InvalidLongitude);
    }
    let (lo, hi) = (a.min(b), a.max(b));
    // hi − 180 is exact for hi ≥ 180. Rounding hi − lo could hide a near tie.
    Ok(if hi - 180. > lo {
        wrap(lo.midpoint(hi - 360.))
    } else {
        lo.midpoint(hi)
    })
}

impl Chart {
    /// Compare all 100 cross-chart pairs, including the same body in each
    /// chart. Use the inclusive orb of [major_aspect] and each host's houses.
    pub fn synastry(&self, other: &Self, orb_deg: f64) -> Result<Synastry, Error> {
        let aspects = static_aspects(self.bodies(), Some(other.bodies()), orb_deg, |p| {
            (p.planet.body, p.planet.position.tropical_deg)
        })?;
        let mut overlays = Vec::with_capacity(self.bodies.len());
        for (a, b) in self.bodies.iter().zip(other.bodies()) {
            overlays.push(Overlay::new(
                a.planet.body,
                a.planet.position.tropical_deg,
                &self.houses,
                b.planet.position.tropical_deg,
                &other.houses,
            )?);
        }
        Ok(Synastry { aspects, overlays })
    }

    /// Bisect each shorter arc independently. At exactly 180° use the
    /// arithmetic mean of the two longitudes in `[0, 360)`, in either order.
    /// Check all 45 midpoint pairs with the inclusive orb of [major_aspect].
    pub fn midpoint_composite(
        &self,
        other: &Self,
        system: CompositeHouses,
        orb_deg: f64,
    ) -> Result<Composite, Error> {
        let axes = Axes::from_angles(
            midpoint(self.axes.ascendant, other.axes.ascendant)?,
            midpoint(self.axes.midheaven, other.axes.midheaven)?,
        );
        let houses = match system {
            CompositeHouses::Equal => Houses::equal(axes.ascendant),
            CompositeHouses::WholeSign => Houses::whole_sign(axes.ascendant),
        }
        .ok_or(Error::UndefinedHouses)?;
        let mut bodies = Vec::with_capacity(self.bodies.len());
        for (a, b) in self.bodies.iter().zip(other.bodies()) {
            let tropical_deg = midpoint(
                a.planet.position.tropical_deg,
                b.planet.position.tropical_deg,
            )?;
            bodies.push(CompositeBody {
                body: a.planet.body,
                tropical_deg,
                sign: zodiac_sign(tropical_deg).ok_or(Error::InvalidLongitude)?,
                house: houses
                    .house_of(tropical_deg)
                    .ok_or(Error::UndefinedHouses)?,
            });
        }
        let aspects = static_aspects(&bodies, None, orb_deg, |p| (p.body, p.tropical_deg))?;
        Ok(Composite {
            axes,
            houses,
            bodies,
            aspects,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        astro::{BODIES, Planet, Position},
        western::Placement,
    };

    #[test]
    fn short_arc_at_the_seam_and_either_side_of_opposition() {
        for (a, b, expected) in [
            (43., 327., 5.), // Astrodienst's Moon example, docs/relationships.md
            (359., 1., 0.),
            (359., 1_f64.next_up(), 2_f64.powi(-53)),
            (360_f64.next_down(), 0., 0.), // 360° after rounding
            (0., 180_f64.next_down(), 90_f64.next_down()),
            (0., 180., 90.),
            (0., 180_f64.next_up(), 270.),
            // Both raw separations below round to 180°.
            (1_f64.next_down(), 181., 271.),
            (1_f64.next_up(), 181., 91.),
        ] {
            assert_eq!(midpoint(a, b), Ok(expected));
            assert_eq!(midpoint(b, a), Ok(expected));
        }
        for x in [f64::NAN, f64::INFINITY, -1., 360.] {
            assert_eq!(midpoint(x, 0.), Err(Error::InvalidLongitude));
            assert_eq!(midpoint(0., x), Err(Error::InvalidLongitude));
        }
    }

    // Put all ten bodies together so every possible pair is in orb.
    fn cluster(axes: Axes, houses: Houses, tropical_deg: f64) -> Chart {
        let bodies = BODIES
            .into_iter()
            .map(|body| Placement {
                planet: Planet {
                    body,
                    position: Position {
                        tropical_deg,
                        lahiri_deg: 0.,
                        latitude_deg: 0.,
                    },
                    tropical_deg_per_day: 1.,
                    lahiri_deg_per_day: 1.,
                    near_sun: false,
                },
                sign: zodiac_sign(tropical_deg).unwrap(),
                house: houses.house_of(tropical_deg).unwrap(),
            })
            .collect();
        Chart {
            axes,
            houses,
            bodies,
        }
    }

    #[test]
    fn antipodal_charts_keep_every_pair_and_both_house_origins() {
        use CompositeHouses::{Equal, WholeSign};
        let a = cluster(
            Axes::from_angles(20., 300.),
            Houses::equal(20.).unwrap(),
            10.,
        );
        let b = cluster(
            Axes::from_angles(200., 120.),
            Houses::whole_sign(200.).unwrap(),
            190.,
        );
        let comparison = a.synastry(&b, 0.).unwrap();
        assert_eq!(comparison.aspects.len(), 100);
        for (i, hit) in comparison.aspects.iter().enumerate() {
            assert_eq!((hit.a, hit.b), (BODIES[i / 10], BODIES[i % 10]));
            assert_eq!((hit.angle_deg, hit.orb_deg), (180, 0.));
        }
        for (row, body) in comparison.overlays.iter().zip(BODIES) {
            assert_eq!((row.body, row.a_in_b, row.b_in_a), (body, 7, 6));
        }

        for (system, first, house) in [(Equal, 110., 12), (WholeSign, 90., 1)] {
            let c = a.midpoint_composite(&b, system, 0.).unwrap();
            assert_eq!(b.midpoint_composite(&a, system, 0.).unwrap(), c);
            assert_eq!(c.axes, Axes::from_angles(110., 210.));
            assert_eq!(c.houses.cusps()[0], first);
            assert_eq!(c.aspects.len(), 45);
            assert!(c.aspects.iter().all(|h| h.a != h.b && h.angle_deg == 0));
            for p in c.bodies {
                assert_eq!((p.tropical_deg, p.sign, p.house), (100., 4, house));
            }
        }
        // B's longitude now falls on A's first cusp, 10° from A's cluster.
        let edge = cluster(b.axes, b.houses, 20.);
        let hits = a.synastry(&edge, 10.).unwrap();
        assert_eq!(hits.overlays[0].b_in_a, 1);
        assert_eq!(hits.aspects.len(), 100);
        assert!(
            a.synastry(&edge, 10_f64.next_down())
                .unwrap()
                .aspects
                .is_empty()
        );
        for orb in [-1., f64::NAN, 10_f64.next_up()] {
            assert_eq!(a.synastry(&b, orb), Err(Error::InvalidAspect));
            assert_eq!(
                a.midpoint_composite(&b, Equal, orb),
                Err(Error::InvalidAspect)
            );
        }
    }
}
