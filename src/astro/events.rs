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

const STEP: f64 = DAYSEC / 2.;
const CONTACT: f64 = 1e-9;

// Short signed arc, without adding a half turn to small differences.
pub(super) fn distance(longitude: f64, target: f64) -> f64 {
    let d = longitude - target;
    d - 360.0 * (d / 360.0).round()
}

pub(super) fn bisect(
    mut left: f64,
    mut right: f64,
    negative_left: bool,
    value: impl Fn(f64) -> Result<f64, Error>,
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

    pub(super) fn events(
        &self,
        body: Body,
        start: f64,
        end: f64,
        targets: &[f64],
        select: fn(Position) -> f64,
        birth: Option<(f64, f64)>,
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
        let longitude = |t: f64| -> Result<f64, Error> {
            // Geocentric directions use TT alone. No Earth rotation or site enters.
            let day = (t / DAYSEC).floor();
            let epoch = Epoch::from_days(DJ00 + day, 0., (t - day * DAYSEC) / DAYSEC, t);
            Ok(select(epoch.directions(Some(self), [body])?[0]))
        };
        let velocity =
            |t: f64| -> Result<f64, Error> { Ok(rate(longitude(t - 60.)?, longitude(t + 60.)?)) };
        // Anchor and pad the grid so splitting the query at a returned time
        // preserves the same brackets and half-open ownership.
        let first = (start / STEP).floor() as i32 - 1;
        let last = (end / STEP).ceil() as i32 + 1;
        let mut events = Vec::new();
        let mut knots = Vec::new();
        let mut left = f64::from(first) * STEP;
        let mut previous = velocity(left)?;
        for i in first + 1..=last {
            let right = f64::from(i) * STEP;
            let next = velocity(right)?;
            if (previous < 0.) != (next < 0.) {
                let t = bisect(left, right, previous < 0., velocity)?;
                let lon = longitude(t)?;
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
                    knots.push((t, longitude(t)?, false));
                }
            }
            knots.sort_by(|a, b| a.0.total_cmp(&b.0));
            for window in knots.windows(2) {
                let (a, x, turn_a) = window[0];
                let (b, y, turn_b) = window[1];
                for &target in targets {
                    let u = distance(x, target);
                    let v = distance(y, target);
                    if u.abs() > 90.
                        || (turn_a && u.abs() <= CONTACT)
                        || (turn_b && v.abs() <= CONTACT)
                    {
                        continue;
                    }
                    let mut t = if u == 0. {
                        a
                    } else if v != 0. && (u < 0.) != (v < 0.) {
                        bisect(a, b, u < 0., |t| Ok(distance(longitude(t)?, target)))?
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
}
