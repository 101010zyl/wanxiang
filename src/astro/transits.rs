use super::{
    Body, De440s, Epoch, Error, EventKind, LongitudeEvent, advance, aspects::MAJOR_OFFSETS,
    luminaries::BODIES, zodiac_sign,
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

/// A Lahiri sign boundary encounter, counted from the natal Moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ingress {
    /// The moving body's contact with a multiple of 30 degrees.
    pub event: LongitudeEvent,
    /// Sign entered, Aries = 1. Unknown for a grazing contact.
    pub sign: Option<u8>,
    /// Count forward from the natal Moon's sign as 1. Unknown for grazing.
    pub from_moon: Option<u8>,
}

fn contact(event: &LongitudeEvent) -> bool {
    matches!(
        event.kind,
        EventKind::Direct | EventKind::Retrograde | EventKind::Grazing
    )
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
        let natal = self.directions(Some(kernel), BODIES)?;
        let mut labels = Vec::new();
        let mut targets = Vec::new();
        let mut birth = None;
        for (body, position) in BODIES.into_iter().zip(natal) {
            if body == moving {
                birth = Some((self.tt_seconds(), position.tropical_deg));
            }
            for offset in MAJOR_OFFSETS {
                let target = advance(position.tropical_deg, f64::from(offset));
                labels.push((target, body, offset.min(360 - offset)));
                if !targets.contains(&target) {
                    targets.push(target);
                }
            }
        }
        let events = kernel.events(moving, start, end, &targets, |p| p.tropical_deg, birth)?;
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

    /// Search the twelve D1 sign boundaries on the moving Lahiri zodiac.
    /// Count each entered sign relative to the Moon at this birth epoch.
    /// See [De440s::lahiri_events] for TT limits and grazing cases.
    pub fn indian_transits(
        self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
    ) -> Result<Vec<Ingress>, Error> {
        let [moon] = self.directions(Some(kernel), [Body::Moon])?;
        let natal = zodiac_sign(moon.lahiri_deg).ok_or(Error::InvalidLongitude)?;
        let edges: [f64; 12] = std::array::from_fn(|i| i as f64 * 30.);
        let events = kernel.lahiri_events(moving, start, end, &edges)?;
        Ok(events
            .into_iter()
            .filter_map(|event| ingress(event, natal))
            .collect())
    }
}

fn ingress(event: LongitudeEvent, natal: u8) -> Option<Ingress> {
    let edge = (event.longitude_deg / 30.) as u8;
    let sign = match event.kind {
        EventKind::Direct => Some(edge + 1),
        EventKind::Retrograde => Some((edge + 11) % 12 + 1),
        EventKind::Grazing => None,
        EventKind::StationDirect | EventKind::StationRetrograde => return None,
    };
    Some(Ingress {
        event,
        sign,
        from_moon: sign.map(|s| (s + 12 - natal) % 12 + 1),
    })
}

#[cfg(test)]
mod tests {
    use super::{EventKind::*, *};

    #[test]
    fn sign_after_crossing_and_inclusive_count_from_moon() {
        for edge in 0..12 {
            let at = |kind| LongitudeEvent {
                kind,
                longitude_deg: f64::from(edge) * 30.,
                tt_seconds: 0.,
            };
            for moon in 1..=12 {
                for (kind, sign) in [
                    (Direct, edge + 1),
                    (Retrograde, if edge == 0 { 12 } else { edge }),
                ] {
                    let hit = ingress(at(kind), moon).unwrap();
                    let count =
                        (moon..=12).chain(1..moon).position(|s| s == sign).unwrap() as u8 + 1;
                    assert_eq!((hit.sign, hit.from_moon), (Some(sign), Some(count)));
                }
            }
            let uncertain = ingress(at(Grazing), 1).unwrap();
            assert_eq!((uncertain.sign, uncertain.from_moon), (None, None));
            assert_eq!(ingress(at(StationDirect), 1), None);
            assert_eq!(ingress(at(StationRetrograde), 1), None);
        }
    }
}
