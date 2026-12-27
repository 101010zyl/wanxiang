use super::aspects::MAJOR_OFFSETS;
use crate::{
    Error,
    astro::{BODIES, Body, De440s, Epoch, EventKind, LongitudeEvent, advance, distance},
};

/// A moving body's contact with one of the ten fixed tropical natal directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transit {
    /// Body in the birth chart.
    pub natal: Body,
    /// Shorter arc at the requested aspect, in degrees.
    pub angle_deg: u16,
    /// The moving body's target and crossing sense, or a possible tangency.
    pub event: LongitudeEvent,
}

fn contact(event: &LongitudeEvent) -> bool {
    matches!(
        event.kind,
        EventKind::Direct | EventKind::Retrograde | EventKind::Grazing
    )
}

// The entire supported age span maps to less than 154 ephemeris days.
// The Sun travels less than half a turn, including a crossing of 0°.
pub(super) fn directed(base: f64, natal_sun: f64, sun: f64) -> f64 {
    if base == natal_sun {
        sun
    } else {
        advance(base, distance(sun, natal_sun))
    }
}

impl Epoch {
    /// Search for the five major tropical aspects of `moving` to all ten
    /// bodies at this birth epoch. Keep repeated passes and every natal
    /// match to the same degree. See [De440s::tropical_events] for TT limits.
    pub fn western_transits(
        self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
    ) -> Result<Vec<Transit>, Error> {
        self.natal_contacts(kernel, moving, start, end, false)
    }

    pub(super) fn natal_contacts(
        self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
        solar_arc: bool,
    ) -> Result<Vec<Transit>, Error> {
        let natal = self.directions(Some(kernel), BODIES)?;
        let mut labels = Vec::new();
        let mut targets = Vec::new();
        let index = BODIES
            .iter()
            .position(|&b| b == moving)
            .expect("ten bodies");
        let base = natal[index].tropical_deg;
        let sun = natal[0].tropical_deg;
        for (body, position) in BODIES.into_iter().zip(natal) {
            for offset in MAJOR_OFFSETS {
                let target = advance(position.tropical_deg, f64::from(offset));
                labels.push((target, body, offset.min(360 - offset)));
                if !targets.contains(&target) {
                    targets.push(target);
                }
            }
        }
        let driver = if solar_arc { Body::Sun } else { moving };
        let events = kernel.events(
            driver,
            start,
            end,
            &targets,
            |p| {
                if solar_arc {
                    directed(base, sun, p.tropical_deg)
                } else {
                    p.tropical_deg
                }
            },
            Some((self.tt_seconds(), base)),
        )?;
        let mut hits = Vec::new();
        for event in events.into_iter().filter(contact) {
            for &(target, natal, angle_deg) in &labels {
                if target == event.longitude_deg {
                    hits.push(Transit {
                        natal,
                        angle_deg,
                        event,
                    });
                }
            }
        }
        Ok(hits)
    }

    /// All passages of the tropical Sun through its birth longitude in the
    /// given TT interval, including any contact at birth. No birthday rounding.
    pub fn solar_returns(
        self,
        kernel: &De440s<'_>,
        start: f64,
        end: f64,
    ) -> Result<Vec<LongitudeEvent>, Error> {
        let [sun] = self.directions(Some(kernel), [Body::Sun])?;
        let mut events = kernel.events(
            Body::Sun,
            start,
            end,
            &[sun.tropical_deg],
            |p| p.tropical_deg,
            Some((self.tt_seconds(), sun.tropical_deg)),
        )?;
        events.retain(contact);
        Ok(events)
    }
}
