use super::{
    AspectPair, HouseSystem, Houses, Transit, houses::houses_at, major_aspect, transits::directed,
};
use crate::{
    Error,
    astro::{Axes, BODIES, Body, De440s, Epoch, TT_RANGE, distance, epoch_at, wrap},
};

/// TT days of target time per ephemeris day (Astrolog's standard -pd key).
pub const PROGRESSION_YEAR_DAYS: f64 = 365.24219;

/// Direct progression of the ten tropical longitudes, from birth onward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressionMethod {
    /// Each body advances by its own motion, one ephemeris day per year.
    Secondary,
    /// Advance all natal positions by the secondary Sun's actual arc.
    SolarArc,
}

/// How the meridian advances, independent of the body's progression method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMethod {
    /// Add 0.98564733° per progression year to the local sidereal angle.
    NaibodRa,
    /// Advance the natal Midheaven in longitude by the secondary Sun's arc.
    SolarArcMc,
}

/// Angles and cusps at the progressed meridian and the supplied latitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressedHouses {
    /// Right ascension of the Midheaven in degrees.
    pub armc_deg: f64,
    /// True obliquity at the progressed ephemeris instant, in degrees.
    pub obliquity_deg: f64,
    /// Tropical Ascendant, Descendant, Midheaven and Imum Coeli.
    pub axes: Axes,
    /// Recomputed cusps in the requested system.
    pub houses: Houses,
}

/// One moving point and its fixed natal direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressedBody {
    /// Identity in [Epoch::planets] order.
    pub body: Body,
    /// Natal tropical longitude, in degrees.
    pub natal_deg: f64,
    /// Progressed or directed tropical longitude, in degrees.
    pub tropical_deg: f64,
    /// Signed change in degrees per target day.
    pub tropical_deg_per_day: f64,
}

/// A snapshot with the ephemeris time separate from the target time.
#[derive(Clone, Debug, PartialEq)]
pub struct Progressions {
    /// Ephemeris TT seconds from J2000, one day per year past birth.
    pub progressed_tt_seconds: f64,
    /// Forward arc in degrees for [ProgressionMethod::SolarArc] only.
    pub solar_arc_deg: Option<f64>,
    /// Ten bodies in [Epoch::planets] order.
    pub bodies: [ProgressedBody; 10],
}

impl Progressions {
    /// Compare each moving point (a) against each fixed natal point (b).
    /// Includes self-contacts. The phase threshold is in ephemeris days.
    pub fn aspects(&self, orb_deg: f64) -> Result<Vec<AspectPair>, Error> {
        self.cross_aspects(self, false, orb_deg)
    }

    pub(super) fn cross_aspects(
        &self,
        other: &Self,
        both: bool,
        orb_deg: f64,
    ) -> Result<Vec<AspectPair>, Error> {
        let mut hits = Vec::new();
        for a in &self.bodies {
            for b in &other.bodies {
                let (longitude, rate) = if both {
                    (
                        b.tropical_deg,
                        b.tropical_deg_per_day * PROGRESSION_YEAR_DAYS,
                    )
                } else {
                    (b.natal_deg, 0.)
                };
                if let Some(aspect) = major_aspect(
                    a.tropical_deg,
                    a.tropical_deg_per_day * PROGRESSION_YEAR_DAYS,
                    longitude,
                    rate,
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

/// Exact aspect of a progressed point to a fixed natal longitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressionEvent {
    /// Ephemeris TT seconds from J2000 at the contact.
    pub progressed_tt_seconds: f64,
    /// Contact with the event time expressed in target TT seconds from J2000.
    pub contact: Transit,
}

fn progressed_time(birth: f64, target: f64) -> Result<f64, Error> {
    if !TT_RANGE.contains(&birth) || !(birth..=TT_RANGE.end).contains(&target) {
        return Err(Error::InvalidEventSearch);
    }
    Ok(birth + (target - birth) / PROGRESSION_YEAR_DAYS)
}

impl Epoch {
    fn progressed_epoch(self, target: f64) -> Result<Self, Error> {
        let birth = self.tt_seconds();
        let p = progressed_time(birth, target)?;
        if target == TT_RANGE.end {
            return Err(Error::InvalidEventSearch);
        }
        // Preserve the original split Julian date for exact birth contacts.
        if p == birth { Ok(self) } else { epoch_at(p) }
    }

    /// Compute progressed axes and house cusps for an east longitude and
    /// geodetic latitude in degrees. Use the same TT bounds as
    /// [Self::western_progressions]. See docs/progressions.md.
    pub fn progressed_houses(
        self,
        kernel: &De440s<'_>,
        target: f64,
        longitude: f64,
        latitude: f64,
        system: HouseSystem,
        method: AngleMethod,
    ) -> Result<ProgressedHouses, Error> {
        let epoch = self.progressed_epoch(target)?;
        let (natal, birth_tilt) = self.local_angles(longitude, latitude)?;
        let (_, tilt) = epoch.local_angles(longitude, latitude)?;
        let local = match method {
            AngleMethod::NaibodRa => {
                let age = (target - self.tt_seconds()) / (86_400. * PROGRESSION_YEAR_DAYS);
                natal + (0.98564733 * age).to_radians()
            }
            AngleMethod::SolarArcMc if epoch.tt_seconds() == self.tt_seconds() => natal,
            AngleMethod::SolarArcMc => {
                let [sun] = self.directions(Some(kernel), [Body::Sun])?;
                let [moving] = epoch.directions(Some(kernel), [Body::Sun])?;
                let arc = distance(moving.tropical_deg, sun.tropical_deg).max(0.);
                // Convert the natal meridian to ecliptic longitude and the
                // directed MC back to right ascension at the new obliquity.
                let mc = natal.sin().atan2(natal.cos() * birth_tilt.cos()) + arc.to_radians();
                (mc.sin() * tilt.cos()).atan2(mc.cos())
            }
        };
        let (axes, houses) = houses_at(local, tilt, latitude, system)?;
        Ok(ProgressedHouses {
            armc_deg: wrap(local.to_degrees()),
            obliquity_deg: tilt.to_degrees(),
            axes,
            houses,
        })
    }

    /// Secondary progressions or true solar arc at a target instant.
    /// Both instants must be in 1900–2052 TT. The target cannot precede birth.
    pub fn western_progressions(
        self,
        kernel: &De440s<'_>,
        target: f64,
        method: ProgressionMethod,
    ) -> Result<Progressions, Error> {
        let epoch = self.progressed_epoch(target)?;
        let natal = self.directions(Some(kernel), BODIES)?;
        let mut moving = epoch.planets(kernel)?;
        let natal_sun = natal[0].tropical_deg;
        // The Sun advances less than 180° over the full supported span.
        // Rounding at a subsecond age can put it just behind its natal position.
        if distance(moving[0].position.tropical_deg, natal_sun) < 0. {
            moving[0].position.tropical_deg = natal_sun;
        }
        let sun = moving[0];
        let solar = method == ProgressionMethod::SolarArc;
        let bodies = std::array::from_fn(|i| {
            let base = natal[i].tropical_deg;
            let (lon, rate) = if solar {
                (
                    directed(base, natal_sun, sun.position.tropical_deg),
                    sun.tropical_deg_per_day,
                )
            } else {
                (
                    moving[i].position.tropical_deg,
                    moving[i].tropical_deg_per_day,
                )
            };
            ProgressedBody {
                body: moving[i].body,
                natal_deg: base,
                tropical_deg: lon,
                tropical_deg_per_day: rate / PROGRESSION_YEAR_DAYS,
            }
        });
        Ok(Progressions {
            progressed_tt_seconds: epoch.tt_seconds(),
            solar_arc_deg: solar.then(|| distance(sun.position.tropical_deg, natal_sun)),
            bodies,
        })
    }

    /// Search for one body's major contacts in a target TT interval
    /// `[start, end)` within 1900–2052, starting no earlier than birth.
    /// See docs/progressions.md for precision and grazing limits.
    pub fn progression_events(
        self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
        method: ProgressionMethod,
    ) -> Result<Vec<ProgressionEvent>, Error> {
        let birth = self.tt_seconds();
        if start >= end {
            return Err(Error::InvalidEventSearch);
        }
        // A returned target TT can round onto the other side of its
        // ephemeris root. Pad the scan and decide ownership in target time.
        let lo = (progressed_time(birth, start)? - 1.).max(TT_RANGE.start);
        let hi = (progressed_time(birth, end)? + 1.).min(TT_RANGE.end);
        let hits = self.natal_contacts(
            kernel,
            moving,
            lo,
            hi,
            method == ProgressionMethod::SolarArc,
        )?;
        Ok(hits
            .into_iter()
            .filter_map(|mut contact| {
                let p = contact.event.tt_seconds;
                let target = birth + (p - birth) * PROGRESSION_YEAR_DAYS;
                contact.event.tt_seconds = target;
                (start..end).contains(&target).then_some(ProgressionEvent {
                    progressed_tt_seconds: p,
                    contact,
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_for_year_and_wrap() {
        let birth = -100_000_000.;
        let target = birth + 10. * 86400. * PROGRESSION_YEAR_DAYS;
        assert_eq!(progressed_time(birth, target), Ok(birth + 864_000.));
        assert_eq!(directed(355., 357., 7.), 5.);
        assert_eq!(directed(357., 357., 7.), 7.);
        for t in [f64::NAN, birth - 1., TT_RANGE.end + 1.] {
            assert_eq!(progressed_time(birth, t), Err(Error::InvalidEventSearch));
        }
    }
}
