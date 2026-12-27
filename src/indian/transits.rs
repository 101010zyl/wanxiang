use crate::{
    Error,
    astro::{Body, De440s, Epoch, EventKind, LongitudeEvent, zodiac_sign},
};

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

/// Sign changes and stations found in the same Lahiri search.
#[derive(Clone, Debug, PartialEq)]
pub struct Transits {
    /// Sign contacts, including possible tangencies.
    pub ingresses: Vec<Ingress>,
    /// Turns of the apparent sidereal longitude.
    pub stations: Vec<LongitudeEvent>,
}

impl Epoch {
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
        Ok(self.indian_events(kernel, moving, start, end)?.ingresses)
    }

    /// Search once for both D1 sign contacts and sidereal stations.
    /// Uses the same birth Moon and interval as [Self::indian_transits].
    pub fn indian_events(
        self,
        kernel: &De440s<'_>,
        moving: Body,
        start: f64,
        end: f64,
    ) -> Result<Transits, Error> {
        let [moon] = self.directions(Some(kernel), [Body::Moon])?;
        let natal = zodiac_sign(moon.lahiri_deg).ok_or(Error::InvalidLongitude)?;
        let edges: [f64; 12] = std::array::from_fn(|i| i as f64 * 30.);
        let events = kernel.lahiri_events(moving, start, end, &edges)?;
        let mut ingresses = Vec::new();
        let mut stations = Vec::new();
        for event in events {
            match ingress(event, natal) {
                Some(hit) => ingresses.push(hit),
                None => stations.push(event),
            }
        }
        Ok(Transits {
            ingresses,
            stations,
        })
    }
}

fn ingress(event: LongitudeEvent, natal: u8) -> Option<Ingress> {
    if matches!(
        event.kind,
        EventKind::StationDirect | EventKind::StationRetrograde
    ) {
        return None;
    }
    let sign = event.entered_sign();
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
