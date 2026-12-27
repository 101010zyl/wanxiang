use super::{
    Body, DAYSEC, DJ00, De440s, Epoch, Error, Position, clock::TT_RANGE, luminaries::rate,
};

/// Longitude events of a single geocentric target in the requested zodiac.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// Increasing longitude through a requested target.
    Direct,
    /// Decreasing longitude through a requested target.
    Retrograde,
    /// Turn from retrograde to direct motion.
    StationDirect,
    /// Turn from direct to retrograde motion.
    StationRetrograde,
    /// A target within 10⁻⁹ degrees of a turn. The crossing count is uncertain.
    Grazing,
}

/// A turn or contact with a longitude fixed in the requested zodiac.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongitudeEvent {
    /// TT seconds since 2000-01-01 12:00 TT.
    pub tt_seconds: f64,
    /// Longitude in the selected zodiac at a turn, or the requested target for a contact.
    pub longitude_deg: f64,
    /// Direction after a turn, crossing sense or possible tangency.
    pub kind: EventKind,
}

impl LongitudeEvent {
    /// Sign entered at a 30° boundary (Aries = 1). Turns, possible
    /// tangencies and contacts inside a sign do not establish an ingress.
    pub fn entered_sign(self) -> Option<u8> {
        if !(0.0..360.0).contains(&self.longitude_deg) || self.longitude_deg % 30. != 0. {
            return None;
        }
        let edge = (self.longitude_deg / 30.) as u8;
        match self.kind {
            EventKind::Direct => Some(edge + 1),
            EventKind::Retrograde => Some(if edge == 0 { 12 } else { edge }),
            _ => None,
        }
    }
}

const STEP: f64 = DAYSEC / 2.;
const CONTACT: f64 = 1e-9;
// Bound the longitude change from nut00b to nut06a, including padding (docs/events.md).
const GUARD: f64 = 5e-6;

// Short signed arc, without adding a half turn to small differences.
pub(crate) fn distance(longitude: f64, target: f64) -> f64 {
    let d = longitude - target;
    d - 360.0 * (d / 360.0).round()
}

pub(crate) fn bisect(
    mut left: f64,
    mut right: f64,
    negative_left: bool,
    mut value: impl FnMut(f64) -> Result<f64, Error>,
) -> Result<f64, Error> {
    while right - left > 0.001 {
        let mid = (left + right) / 2.;
        let residual = value(mid)?;
        if residual == 0. {
            return Ok(mid);
        }
        if (residual < 0.) == negative_left {
            left = mid;
        } else {
            right = mid;
        }
    }
    Ok((left + right) / 2.)
}

impl De440s<'_> {
    /// Find tropical turns and contacts with fixed longitudes in `[start, end)`.
    /// Inputs are TT seconds from J2000. Use at most 366 days within 1900–2052
    /// TT, and up to 360 distinct targets in `[0, 360)`. An empty slice selects
    /// only stations. A half-day scan brackets rate reversals. Close to a turn,
    /// [EventKind::Grazing] replaces uncertain crossings. See docs/events.md.
    pub fn tropical_events(
        &self,
        body: Body,
        start: f64,
        end: f64,
        targets: &[f64],
    ) -> Result<Vec<LongitudeEvent>, Error> {
        self.events(body, start, end, targets, |p| p.tropical_deg, None)
    }

    /// Like [Self::tropical_events], with fixed Lahiri targets. The zodiac
    /// origin moves during the search, including in each rate measurement.
    pub fn lahiri_events(
        &self,
        body: Body,
        start: f64,
        end: f64,
        targets: &[f64],
    ) -> Result<Vec<LongitudeEvent>, Error> {
        self.events(body, start, end, targets, |p| p.lahiri_deg, None)
    }

    pub(crate) fn events(
        &self,
        body: Body,
        start: f64,
        end: f64,
        targets: &[f64],
        select: impl Fn(Position) -> f64,
        birth: Option<(f64, f64)>,
    ) -> Result<Vec<LongitudeEvent>, Error> {
        search(start, end, targets, birth, |t, full| {
            // Geocentric directions use TT alone. No Earth rotation or site enters.
            let day = (t / DAYSEC).floor();
            let jd = DJ00 + day;
            let tt = (t - day * DAYSEC) / DAYSEC;
            let epoch = if full {
                Epoch::from_days(jd, 0., tt, t)
            } else {
                Epoch::from_nutation(jd, 0., tt, t, sofars::pnp::nut00b(jd, tt))
            };
            Ok(select(epoch.directions(Some(self), [body])?[0]))
        })
    }
}

fn search(
    start: f64,
    end: f64,
    targets: &[f64],
    birth: Option<(f64, f64)>,
    longitude: impl Fn(f64, bool) -> Result<f64, Error>,
) -> Result<Vec<LongitudeEvent>, Error> {
    if !(start >= TT_RANGE.start && end <= TT_RANGE.end && start < end)
        || end - start > 366. * DAYSEC
        || targets.len() > 360
        || targets
            .iter()
            .enumerate()
            .any(|(i, x)| !(0.0..360.0).contains(x) || targets[..i].contains(x))
    {
        return Err(Error::InvalidEventSearch);
    }
    let velocity = |t: f64, full| -> Result<f64, Error> {
        Ok(rate(longitude(t - 60., full)?, longitude(t + 60., full)?))
    };
    let grid_rate = |t| {
        let v = velocity(t, false)?;
        if v.abs() <= 2. * GUARD * (DAYSEC / 120.) {
            velocity(t, true)
        } else {
            Ok(v)
        }
    };
    // Anchor and pad the grid so splitting the query at a returned time
    // preserves the same brackets and half-open ownership.
    let first = (start / STEP).floor() as i32 - 1;
    let last = (end / STEP).ceil() as i32 + 1;
    let mut events = Vec::new();
    let mut knots = Vec::new();
    let mut left = f64::from(first) * STEP;
    let mut previous = grid_rate(left)?;
    for i in first + 1..=last {
        let right = f64::from(i) * STEP;
        let next = grid_rate(right)?;
        if (previous < 0.) != (next < 0.) {
            let t = bisect(left, right, previous < 0., |t| velocity(t, true))?;
            let lon = longitude(t, true)?;
            let kind = if next < 0. {
                EventKind::StationRetrograde
            } else {
                EventKind::StationDirect
            };
            events.push(LongitudeEvent {
                tt_seconds: t,
                longitude_deg: lon,
                kind,
            });
            knots.push((t, lon, true));
            for &target in targets {
                if distance(lon, target).abs() <= CONTACT {
                    events.push(LongitudeEvent {
                        tt_seconds: t,
                        longitude_deg: target,
                        kind: EventKind::Grazing,
                    });
                }
            }
        }
        left = right;
        previous = next;
    }
    if !targets.is_empty() {
        let turns = knots.len();
        for i in first..=last {
            let t = f64::from(i) * STEP;
            // Replace a nearby grid point with the extremum so a shallow
            // excursion cannot also be counted on a neighboring segment.
            if !knots[..turns]
                .iter()
                .any(|(s, _, _)| (s - t).abs() < STEP / 2.)
            {
                let mut x = longitude(t, false)?;
                // Protect the short-arc cutoff and the antipode as well as the target.
                if targets.iter().any(|&target| {
                    let d = distance(x, target).abs();
                    d <= GUARD || (d - 90.).abs() <= GUARD || d >= 180. - GUARD
                }) {
                    x = longitude(t, true)?;
                }
                knots.push((t, x, false));
            }
        }
        knots.sort_by(|a, b| a.0.total_cmp(&b.0));
        for window in knots.windows(2) {
            let (a, x, turn_a) = window[0];
            let (b, y, turn_b) = window[1];
            for &target in targets {
                let u = distance(x, target);
                let v = distance(y, target);
                if u.abs() > 90. || (turn_a && u.abs() <= CONTACT) || (turn_b && v.abs() <= CONTACT)
                {
                    continue;
                }
                let mut t = if u == 0. {
                    a
                } else if v != 0. && (u < 0.) != (v < 0.) {
                    let mut full = false;
                    bisect(a, b, u < 0., |t| {
                        let d = distance(longitude(t, full)?, target);
                        if !full && d.abs() <= GUARD {
                            full = true;
                            return Ok(distance(longitude(t, true)?, target));
                        }
                        Ok(d)
                    })?
                } else {
                    continue;
                };
                // Correct the one passage on the birth arc before clipping.
                // A return on the far side of a turn is a different event.
                if let Some((at, lon)) = birth
                    && target == lon
                    && (at - t).abs() <= STEP
                    && !knots
                        .iter()
                        .any(|&(k, _, turn)| turn && (at < k) != (t < k))
                {
                    t = at;
                }
                events.push(LongitudeEvent {
                    tt_seconds: t,
                    longitude_deg: target,
                    kind: if v > u {
                        EventKind::Direct
                    } else {
                        EventKind::Retrograde
                    },
                });
            }
        }
    }
    events.retain(|event| (start..end).contains(&event.tt_seconds));
    events.sort_by(|a, b| a.tt_seconds.total_cmp(&b.tt_seconds));
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::{EventKind::*, *};

    fn event(tt_seconds: f64, longitude_deg: f64, kind: EventKind) -> LongitudeEvent {
        LongitudeEvent {
            tt_seconds,
            longitude_deg,
            kind,
        }
    }

    #[test]
    fn only_boundary_crossings_enter_a_sign() {
        for kind in [StationDirect, StationRetrograde, Grazing] {
            assert_eq!(event(0., 0., kind).entered_sign(), None);
        }
        for lon in [30_f64.next_down(), 30_f64.next_up(), 360., f64::NAN] {
            assert_eq!(event(0., lon, Direct).entered_sign(), None);
        }
        assert_eq!(event(0., 0., Retrograde).entered_sign(), Some(12));
        assert_eq!(event(0., 0., Direct).entered_sign(), Some(1));
    }

    #[test]
    fn two_passes_and_grazing_contacts_split_at_the_turn() {
        // The parabola reaches 30° at half a step and 30° − 1/16° at both quarters.
        let target = 30. - 1. / 16.;
        let near = 30. - 5e-10;
        let find = |a, b| {
            search(a, b, &[target, 30., near], None, |t, _| {
                Ok(30. - (t / STEP - 0.5).powi(2))
            })
            .unwrap()
        };
        let turn = STEP / 2.;
        let rows = [
            event(STEP / 4., target, Direct),
            event(turn, 30., StationRetrograde),
            event(turn, 30., Grazing),
            event(turn, near, Grazing),
            event(3. * STEP / 4., target, Retrograde),
        ];
        assert_eq!(find(0., STEP), rows);
        for i in [0, 1, 4] {
            let split = rows[i].tt_seconds;
            assert_eq!(find(0., split), rows[..i]);
            assert_eq!(find(split, STEP), rows[i..]);
        }
    }

    #[test]
    fn recheck_uncertain_rates_grid_hits_and_midpoints() {
        // A 1 µ° rise in 120 s. Opposite errors at ±60 s suggest a 6 µ° fall.
        let midpoint = STEP / 2.;
        let target = midpoint / 120. * 1e-6;
        let rows = search(-STEP, STEP, &[0., target], None, |t, full| {
            let error = if full { 0. } else { -t.signum() * 3.5e-6 };
            Ok((t / 120. * 1e-6 + error).rem_euclid(360.))
        })
        .unwrap();
        assert_eq!(
            rows,
            [event(0., 0., Direct), event(midpoint, target, Direct)]
        );
    }

    #[test]
    fn screening_cannot_create_a_crossing_at_the_antipode() {
        // Travel just under 90° per step, ending on either side of 180°.
        for start in [89.999999, 90.000002] {
            let rows = search(0., STEP, &[0.], None, |t, full| {
                let error = if full {
                    0.
                } else {
                    (t - STEP / 2.).signum() * 3e-6
                };
                Ok((start + t / STEP * 89.999999 + error).rem_euclid(360.))
            })
            .unwrap();
            assert!(rows.is_empty());
        }
    }

    #[test]
    fn only_the_pass_on_the_birth_side_of_a_turn_is_anchored() {
        let at = 2.;
        let longitude = |t: f64, _| Ok(30. + (t / STEP - 0.5).powi(2));
        let target = longitude(at, true).unwrap();
        let find = |a, b| search(a, b, &[target], Some((at, target)), longitude).unwrap();
        assert!(find(0., at).is_empty());
        let rows = find(at, STEP);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], event(at, target, Retrograde));
        assert_eq!(rows[1], event(STEP / 2., 30., StationDirect));
        // Reflection about the minimum gives the second pass at STEP − at.
        assert_eq!(rows[2].kind, Direct);
        assert!((rows[2].tt_seconds - (STEP - at)).abs() < 0.001);
    }

    #[test]
    fn zero_crossing_is_counted_once_and_the_antipode_is_skipped() {
        let rows = search(-STEP, STEP, &[0., 180.], None, |t, _| {
            Ok((t / STEP).rem_euclid(360.))
        })
        .unwrap();
        assert_eq!(rows, [event(0., 0., Direct)]);
    }

    #[test]
    fn invalid_searches_are_rejected_before_sampling() {
        let too_many: [f64; 361] = std::array::from_fn(|i| i as f64 / 2.);
        for (start, end, targets) in [
            (1., 0., &[][..]),
            (0., 0., &[]),
            (0., f64::NAN, &[]),
            (TT_RANGE.start - 1., TT_RANGE.start, &[]),
            (TT_RANGE.end, TT_RANGE.end + 1., &[]),
            (0., 366. * DAYSEC + 1., &[]),
            (0., 1., &[-1.]),
            (0., 1., &[360.]),
            (0., 1., &[f64::NAN]),
            (0., 1., &[0., -0.]),
            (0., 1., &too_many),
        ] {
            assert_eq!(
                search(start, end, targets, None, |_, _| unreachable!()),
                Err(Error::InvalidEventSearch)
            );
        }
    }
}
