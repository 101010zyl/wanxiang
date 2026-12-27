//! Changes to tropical houses and signs and Lahiri quarters over a birth window.

use crate::{
    Error,
    astro::{
        BODIES, Body, De440s, Epoch, EventKind, LongitudeEvent, TT_RANGE, bisect, distance,
        epoch_at, wrap, zodiac_sign,
    },
    western::HouseSystem,
};
use sofars::consts::DAYSEC;

/// Placement affected by moving the birth instant at a fixed site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Tropical sign (1–12).
    TropicalSign,
    /// Absolute Lahiri quarter (1–108), starting at Ashwini pada 1.
    LahiriPada,
    /// Tropical house (1–12) under the requested system.
    House,
}

/// A boundary in an interval of possible birth times.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BirthChange {
    /// TT seconds since 2000-01-01 12:00 TT.
    pub tt_seconds: f64,
    /// None for the ascendant.
    pub body: Option<Body>,
    /// Determines the numbering of both labels.
    pub kind: ChangeKind,
    /// One-based label just before the crossing.
    pub before: u8,
    /// One-based label just after the crossing.
    pub after: u8,
    /// Near a turn the labels are adjacent candidates in increasing
    /// longitude order. A change is uncertain.
    pub grazing: bool,
}

const STEP: f64 = 120.;

// Anchor to J2000 with a preceding cell for whole-sign state. Round up
// to seconds first so even the smallest positive end survives division.
fn grid(start: f64, end: f64) -> (f64, f64) {
    let first = ((start / STEP).floor() * STEP - STEP).max(TT_RANGE.start);
    let last = (end.ceil() / STEP).ceil() * STEP;
    (first, last)
}

impl De440s<'_> {
    /// Search a fixed site over a half-open interval of at most one TT day
    /// within 1900–2052. Use TT seconds since J2000, east longitude and
    /// geodetic latitude in degrees (up to ±66°). Uses automatic ΔT.
    /// Includes ten tropical bodies, seven classical Lahiri bodies and
    /// both ascendants. See docs/events.md for limits and D1/D9 decoding.
    pub fn birth_changes(
        &self,
        start: f64,
        end: f64,
        longitude: f64,
        latitude: f64,
        system: HouseSystem,
    ) -> Result<Vec<BirthChange>, Error> {
        if !(start >= TT_RANGE.start && start < end && end <= TT_RANGE.end && end - start <= DAYSEC)
        {
            return Err(Error::InvalidEventSearch);
        }
        if latitude.abs() > 66. && latitude.abs() <= 90. {
            return Err(Error::UnsupportedLatitude);
        }
        let (first, last) = grid(start, end);
        let initial = epoch_at(first)?;
        let rising = |e: Epoch| -> Result<_, Error> {
            let asc = e.axes(longitude, latitude)?.ascendant;
            Ok([asc, wrap(asc - e.lahiri_deg())])
        };
        let mut left = rising(initial)?;
        let signs: [f64; 12] = std::array::from_fn(|i| i as f64 * 30.);
        let padas: [f64; 108] = std::array::from_fn(|i| i as f64 * 10. / 3.);
        let edges = [
            (ChangeKind::TropicalSign, signs.as_slice()),
            (ChangeKind::LahiriPada, padas.as_slice()),
        ];
        let mut changes = Vec::new();
        for body in BODIES {
            let events = self.tropical_events(body, first, last, &signs)?;
            changes.extend(
                events
                    .into_iter()
                    .filter_map(|e| contact(body, ChangeKind::TropicalSign, e)),
            );
            if body.is_classical() {
                let events = self.lahiri_events(body, first, last, &padas)?;
                changes.extend(
                    events
                        .into_iter()
                        .filter_map(|e| contact(body, ChangeKind::LahiriPada, e)),
                );
            }
        }

        let mut a = first;
        let measure = |e: Epoch| -> Result<_, Error> {
            let houses = e.houses(longitude, latitude, system)?;
            let positions = e.directions(Some(self), BODIES)?;
            Ok((houses, positions))
        };
        let mut placements = if system == HouseSystem::WholeSign {
            None
        } else {
            Some(measure(initial)?)
        };
        while a < last {
            let b = a + STEP;
            let next = epoch_at(b)?;
            let right = rising(next)?;
            // At most one rising sign but possibly several padas per cell.
            for (i, (kind, targets)) in edges.into_iter().enumerate() {
                for (k, &target) in targets.iter().enumerate() {
                    let u = distance(left[i], target);
                    if u <= 0. && distance(right[i], target) > 0. {
                        let t = if u == 0. {
                            a
                        } else {
                            bisect(a, b, true, |t| {
                                Ok(distance(rising(epoch_at(t)?)?[i], target))
                            })?
                        };
                        changes.push(BirthChange {
                            tt_seconds: t,
                            body: None,
                            kind,
                            before: if k == 0 { targets.len() as u8 } else { k as u8 },
                            after: k as u8 + 1,
                            grazing: false,
                        });
                    }
                }
            }
            if let Some((houses, positions)) = placements {
                let (new_houses, new_positions) = measure(next)?;
                for (i, body) in BODIES.into_iter().enumerate() {
                    let deg = positions[i].tropical_deg;
                    let before = houses.house_of(deg).ok_or(Error::UndefinedHouses)?;
                    let after = new_houses
                        .house_of(new_positions[i].tropical_deg)
                        .ok_or(Error::UndefinedHouses)?;
                    if before == after {
                        continue;
                    }
                    // The starting cusp of the old house overtakes the body.
                    let index = usize::from(before - 1);
                    let t = if houses.cusps()[index] == deg {
                        a
                    } else {
                        bisect(a, b, true, |t| {
                            let e = epoch_at(t)?;
                            let cusp = e.houses(longitude, latitude, system)?.cusps()[index];
                            let [p] = e.directions(Some(self), [body])?;
                            Ok(distance(cusp, p.tropical_deg))
                        })?
                    };
                    changes.push(BirthChange {
                        tt_seconds: t,
                        body: Some(body),
                        kind: ChangeKind::House,
                        before,
                        after,
                        grazing: false,
                    });
                }
                placements = Some((new_houses, new_positions));
            }
            left = right;
            a = b;
        }

        if system == HouseSystem::WholeSign {
            let asc = zodiac_sign(rising(initial)?[0]).ok_or(Error::UndefinedAxes)?;
            let mut signs: Vec<_> = changes
                .iter()
                .copied()
                .filter(|c| c.kind == ChangeKind::TropicalSign)
                .collect();
            signs.sort_by(|a, b| a.tt_seconds.total_cmp(&b.tt_seconds));
            for (body, p) in BODIES
                .into_iter()
                .zip(initial.directions(Some(self), BODIES)?)
            {
                let sign = zodiac_sign(p.tropical_deg).ok_or(Error::InvalidLongitude)?;
                whole_sign(&signs, body, [asc, sign], &mut changes);
            }
        }
        changes.retain(|c| (start..end).contains(&c.tt_seconds));
        changes.sort_by(|a, b| a.tt_seconds.total_cmp(&b.tt_seconds));
        Ok(changes)
    }
}

fn contact(body: Body, kind: ChangeKind, e: LongitudeEvent) -> Option<BirthChange> {
    let count = if kind == ChangeKind::TropicalSign {
        12
    } else {
        108
    };
    let k = (e.longitude_deg * f64::from(count) / 360.).round() as u8;
    let bounds = (if k == 0 { count } else { k }, k + 1);
    let (before, after) = match e.kind {
        EventKind::Direct | EventKind::Grazing => bounds,
        EventKind::Retrograde => (bounds.1, bounds.0),
        EventKind::StationDirect | EventKind::StationRetrograde => return None,
    };
    Some(BirthChange {
        tt_seconds: e.tt_seconds,
        body: Some(body),
        kind,
        before,
        after,
        grazing: e.kind == EventKind::Grazing,
    })
}

// A body and the ascendant can change sign in either order within a cell.
// Merge on TT so even a brief excursion appears, with ties applied together.
fn whole_sign(signs: &[BirthChange], body: Body, mut state: [u8; 2], out: &mut Vec<BirthChange>) {
    let house = |[asc, sign]: [u8; 2]| (sign + 12 - asc) % 12 + 1;
    for group in signs.chunk_by(|a, b| a.tt_seconds == b.tt_seconds) {
        let mut from = state;
        let mut to = state;
        let mut grazing = false;
        for c in group {
            if c.body.is_some() && c.body != Some(body) {
                continue;
            }
            let i = usize::from(c.body.is_some());
            from[i] = c.before;
            to[i] = c.after;
            if c.grazing {
                grazing = true;
            } else {
                state[i] = c.after;
            }
        }
        let (before, after) = (house(from), house(to));
        if before != after {
            out.push(BirthChange {
                tt_seconds: group[0].tt_seconds,
                body: Some(body),
                kind: ChangeKind::House,
                before,
                after,
                grazing,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_instant_after_j2000_keeps_the_zero_crossing() {
        for t in [-STEP, 0., STEP, TT_RANGE.end - STEP] {
            assert_eq!(grid(t, t.next_up()), (t - STEP, t + STEP));
            assert_eq!(grid(t - 1., t).1, t);
        }
    }

    #[test]
    fn direction_at_every_sign_and_pada() {
        for (kind, n) in [
            (ChangeKind::TropicalSign, 12),
            (ChangeKind::LahiriPada, 108),
        ] {
            for k in 0..n {
                let change = |direction| {
                    contact(
                        Body::Mercury,
                        kind,
                        LongitudeEvent {
                            tt_seconds: 0.,
                            longitude_deg: f64::from(k) * 360. / f64::from(n),
                            kind: direction,
                        },
                    )
                    .unwrap()
                };
                let left = (k + n - 1) % n + 1;
                let d = change(EventKind::Direct);
                let r = change(EventKind::Retrograde);
                let g = change(EventKind::Grazing);
                assert_eq!((d.before, d.after), (left, k + 1));
                assert_eq!((r.before, r.after), (k + 1, left));
                assert_eq!(g, BirthChange { grazing: true, ..d });
            }
        }
    }

    #[test]
    fn simultaneous_whole_sign_ingresses_preserve_house() {
        let asc = BirthChange {
            tt_seconds: 0.,
            body: None,
            kind: ChangeKind::TropicalSign,
            before: 12,
            after: 1,
            grazing: false,
        };
        let sun = BirthChange {
            body: Some(Body::Sun),
            ..asc
        };
        let mut out = Vec::new();
        whole_sign(&[asc, sun], Body::Sun, [12, 12], &mut out);
        assert!(out.is_empty());
        whole_sign(&[asc, sun], Body::Moon, [12, 12], &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].before, out[0].after), (1, 12));
    }

    #[test]
    fn earth_rotates_through_missing_clock_labels() {
        // 1972 change of clock model, 2016 positive leap. See docs/astronomy.md.
        for t in [-883_655_957.84, 536_500_868.5] {
            assert!(crate::astro::clock_from_tt(t).is_err());
            let gast = |dt| epoch_at(t + dt).unwrap().gast_deg();
            // Earth turns about 15 arcseconds in each second on either side.
            for start in [-1., 0.] {
                let arc = distance(gast(start + 1.), gast(start)) * 3600.;
                assert!((15.03..15.05).contains(&arc), "{arc}");
            }
        }
    }
}
