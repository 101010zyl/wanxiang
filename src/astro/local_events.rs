use super::{
    Body, DAYSEC, DJ00, De440s, EopSample, Epoch, Error, PolarMotion, Site, TimeModel, bisect,
    delta_t_seconds, eop, estimate_time, tt_minus_utc,
};
use crate::NaiveDate;
use chrono::Datelike;

/// Earth rotation for one Greenwich calendar day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DayClock {
    /// Offline [estimate_time] with a constant pole.
    Estimate(PolarMotion),
    /// Consecutive UTC midnights, including predictions if supplied.
    Iers {
        /// Opening midnight.
        today: EopSample,
        /// Following midnight, required even if there are no events.
        tomorrow: EopSample,
    },
}

/// Cross when center altitude + angular radius + fixed refraction equals the threshold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horizon {
    /// Threshold in degrees, from −90 through +90. Use −6, −12 or −18 for solar twilight.
    pub altitude_deg: f64,
    /// Constant upward displacement in degrees. Zero for an airless crossing.
    pub refraction_deg: f64,
    /// Spherical radius for upper-limb contacts in km. Zero for center contacts.
    pub radius_km: f64,
}

impl Horizon {
    /// Airless center at a specified altitude.
    pub const fn center(altitude_deg: f64) -> Self {
        Self {
            altitude_deg,
            refraction_deg: 0.,
            radius_km: 0.,
        }
    }
}

/// Relation to the selected threshold over the sampled day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizonStatus {
    /// Above throughout the search.
    AlwaysAbove,
    /// Below throughout the search.
    AlwaysBelow,
    /// At least one resolved crossing.
    Crossing,
    /// An extremum within the angular tolerance, possibly alongside crossings.
    Grazing,
    /// A flat contact or inconsistent sampled track prevents counting events.
    Unresolved,
}

/// A topocentric event. Meridian crossings are independent of the horizon rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalEventKind {
    /// Cross the threshold upward.
    Rise,
    /// Cross the threshold downward.
    Set,
    /// Extremum within 10⁻⁹ degrees of the threshold.
    Grazing,
    /// East to west across the local meridian.
    UpperTransit,
    /// West to east across the local meridian.
    LowerTransit,
}

/// One event within the selected Greenwich day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalEvent {
    /// Crossing or contact type.
    pub kind: LocalEventKind,
    /// Seconds from midnight, including an inserted second at 86400.
    pub elapsed_seconds: f64,
    /// TT seconds from J2000.
    pub tt_seconds: f64,
    /// Airless center altitude in degrees, before applying the horizon rule.
    pub altitude_deg: f64,
    /// See [super::Observation::solar_deflection_limited].
    pub solar_deflection_limited: bool,
}

/// One day of events, with the opening midnight included and the next excluded.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalDay {
    /// Number of clock seconds searched, including any leap adjustment.
    pub duration_seconds: f64,
    /// Offline model at midnight, or `None` for daily IERS input.
    pub time_model: Option<TimeModel>,
    /// Relation to the chosen horizon, independent of meridian transits.
    pub status: HorizonStatus,
    /// Chronological events. At a geographic pole the meridian is undefined.
    pub events: Vec<LocalEvent>,
}

impl DayClock {
    fn epoch(self, date: NaiveDate, t: f64, closing: bool) -> Result<(Epoch, PolarMotion), Error> {
        let days = date.to_epoch_days();
        let midnight = 2440587.5 + f64::from(days);
        let (dut, dt, pole) = match self {
            Self::Estimate(pole) => {
                // The ΔT table is piecewise linear with knots at midnight.
                let s = i64::from(days) * 86400;
                let a = delta_t_seconds(s, 0);
                let b = delta_t_seconds(s + 86400, 0);
                let dt = a + (b - a) * (t / DAYSEC).min(1.);
                let dut = if date.year() < 1972 {
                    0.
                } else {
                    tt_minus_utc(date)? - dt
                };
                (dut, dt, pole)
            }
            Self::Iers { today, tomorrow } => {
                let e = if closing {
                    eop::at_elapsed(date, 0., tomorrow, None)?
                } else {
                    eop::at_elapsed(date, t, today, Some(tomorrow))?
                };
                (e.dut1_seconds, e.delta_t_seconds, e.polar_motion)
            }
        };
        let ut1 = (t + dut) / DAYSEC;
        let tt = ut1 + dt / DAYSEC;
        let seconds = (midnight - DJ00) * DAYSEC + (t + (dut + dt));
        Ok((Epoch::from_days(midnight, ut1, tt, seconds), pole))
    }
}

impl De440s<'_> {
    /// Search one UTC day (UT1 before 1972) from 1900 through 2052.
    /// Use a 15-minute scan with refined extrema, assuming isolated turns.
    /// This is a sampled search. See `docs/local-events.md` for limits.
    pub fn local_events(
        &self,
        date: NaiveDate,
        body: Body,
        site: Site,
        clock: DayClock,
        horizon: Horizon,
    ) -> Result<LocalDay, Error> {
        let start = date
            .and_time(chrono::NaiveTime::MIN)
            .and_utc()
            .fixed_offset();
        crate::solar::civil_time(start)?;
        if !(-90.0..=90.).contains(&horizon.altitude_deg)
            || !(0.0..=90.).contains(&horizon.refraction_deg)
            || !(horizon.radius_km >= 0. && horizon.radius_km.is_finite())
        {
            return Err(Error::InvalidEventSearch);
        }
        let time_model = match clock {
            DayClock::Estimate(_) => Some(estimate_time(start)?.model),
            DayClock::Iers { .. } => None,
        };
        let next = date.succ_opt().ok_or(Error::OutOfRange)?;
        let historical = time_model == Some(TimeModel::Historical);
        let duration_seconds = if historical {
            DAYSEC
        } else {
            DAYSEC + (tt_minus_utc(next)? - tt_minus_utc(date)?)
        };
        let sample = |t: f64| {
            // Use the next day's exact opening state for half-open ownership.
            let (epoch, pole) = if t == duration_seconds && !(historical && next.year() == 1972) {
                clock.epoch(next, 0., true)?
            } else {
                clock.epoch(date, t, false)?
            };
            let o = epoch.observe(self, body, site, pole)?;
            if horizon.radius_km >= o.range_km {
                return Err(Error::InvalidEventSearch);
            }
            let radius = (horizon.radius_km / o.range_km).asin().to_degrees();
            // At the zenith and nadir the east component vanishes.
            let east = o.azimuth_deg.map_or(0., |az| {
                az.to_radians().sin() * o.altitude_deg.to_radians().cos()
            });
            Ok(Sample {
                t,
                residual: o.altitude_deg + radius + horizon.refraction_deg - horizon.altitude_deg,
                east,
                altitude: o.altitude_deg,
                tt: epoch.tt_seconds(),
                limited: o.solar_deflection_limited,
            })
        };
        let (status, events) = search(duration_seconds, site.latitude_deg.abs() < 90., sample)?;
        Ok(LocalDay {
            duration_seconds,
            time_model,
            status,
            events,
        })
    }
}

#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    residual: f64,
    east: f64,
    altitude: f64,
    tt: f64,
    limited: bool,
}

impl Sample {
    fn event(self, kind: LocalEventKind) -> LocalEvent {
        LocalEvent {
            kind,
            elapsed_seconds: self.t,
            tt_seconds: self.tt,
            altitude_deg: self.altitude,
            solar_deflection_limited: self.limited,
        }
    }
}

// Resolve the turn itself before counting crossings on either side of it.
fn extremum(
    mut left: Sample,
    mut right: Sample,
    maximum: bool,
    sample: &impl Fn(f64) -> Result<Sample, Error>,
) -> Result<Sample, Error> {
    // Golden-section search reuses one expensive ephemeris evaluation per step.
    let ratio = (5_f64.sqrt() - 1.) / 2.;
    let mut a = sample(right.t - ratio * (right.t - left.t))?;
    let mut b = sample(left.t + ratio * (right.t - left.t))?;
    while right.t - left.t > 1e-6 {
        if (a.residual < b.residual) == maximum {
            left = a;
            a = b;
            b = sample(left.t + ratio * (right.t - left.t))?;
        } else {
            right = b;
            b = a;
            a = sample(right.t - ratio * (right.t - left.t))?;
        }
    }
    sample((left.t + right.t) / 2.)
}

fn search(
    duration: f64,
    transits: bool,
    sample: impl Fn(f64) -> Result<Sample, Error>,
) -> Result<(HorizonStatus, Vec<LocalEvent>), Error> {
    use LocalEventKind::*;
    const CONTACT: f64 = 1e-9;
    // Short edge steps catch extrema between midnight and the first or last grid point.
    let first = sample(0.)?;
    let last = sample(duration)?;
    // The altitude curve sharpens near the zenith and nadir.
    let edge = |alt: f64| if alt.abs() > 85. { 0.0001 } else { 0.01 };
    let mut base = vec![first, sample(edge(first.altitude))?];
    for i in 1..96 {
        base.push(sample(duration * f64::from(i) / 96.)?);
    }
    base.push(sample(duration - edge(last.altitude))?);
    base.push(last);
    let mut events = Vec::new();
    if transits {
        for w in base.windows(2) {
            let (a, b) = (w[0], w[1]);
            if a.east != 0. && (b.east == 0. || (a.east < 0.) == (b.east < 0.)) {
                continue;
            }
            let kind = if b.east < 0. {
                UpperTransit
            } else {
                LowerTransit
            };
            let t = if a.east == 0. {
                a.t
            } else {
                bisect(a.t, b.t, a.east < 0., |t| Ok(sample(t)?.east))?
            };
            events.push(sample(t)?.event(kind));
        }
    }

    // Keep the meridian brackets independent of the requested horizon.
    let mut grid = vec![first];
    for w in base.windows(2) {
        let (a, b) = (w[0], w[1]);
        // Near a polar standstill two adjacent turns can hide in a single cell.
        let near = a.residual.abs().min(b.residual.abs());
        let steps = if b.t - a.t < 1. {
            1
        } else if near < 1e-5 {
            90
        } else if near < 1e-3 {
            15
        } else {
            1
        };
        for j in 1..steps {
            grid.push(sample(a.t + (b.t - a.t) * f64::from(j) / f64::from(steps))?);
        }
        grid.push(b);
    }
    let mut knots = vec![grid[0]];
    let mut unresolved = false;
    for w in grid.windows(3) {
        let (a, m, b) = (w[0], w[1], w[2]);
        let up = m.residual - a.residual;
        let down = b.residual - m.residual;
        if up == 0. && down == 0. && m.residual.abs() <= CONTACT {
            unresolved = true;
        }
        if (up > 0. && down <= 0.) || (up < 0. && down >= 0.) {
            let turn = extremum(a, b, up > 0., &sample)?;
            knots.push(turn);
        }
    }
    knots.push(*grid.last().unwrap());
    let mut status = if grid[0].residual > 0. {
        HorizonStatus::AlwaysAbove
    } else {
        HorizonStatus::AlwaysBelow
    };
    for w in knots.windows(2) {
        let (a, b) = (w[0], w[1]);
        // Do not certify a monotone span that contradicts a sampled sign.
        if a.t >= b.t
            || grid.iter().any(|p| {
                p.t > a.t
                    && p.t < b.t
                    && (p.residual < a.residual.min(b.residual) - CONTACT
                        || p.residual > a.residual.max(b.residual) + CONTACT)
            })
        {
            unresolved = true;
            break;
        }
        if a.t > 0. && a.residual.abs() <= CONTACT {
            events.push(a.event(Grazing));
            status = HorizonStatus::Grazing;
            continue;
        }
        if b.t < duration && b.residual.abs() <= CONTACT {
            continue;
        }
        let kind = if a.residual < b.residual { Rise } else { Set };
        if a.residual == 0. {
            // One-sided derivative at midnight cancels a quadratic contact.
            let slope = (4. * sample(0.1)?.residual - sample(0.2)?.residual) / 0.2;
            if slope.abs() < 1e-10 {
                events.push(a.event(Grazing));
                status = HorizonStatus::Grazing;
                continue;
            }
            events.push(a.event(kind));
        } else if b.residual != 0. && (a.residual < 0.) != (b.residual < 0.) {
            let t = bisect(a.t, b.t, a.residual < 0., |t| Ok(sample(t)?.residual))?;
            events.push(sample(t)?.event(kind));
        } else {
            continue;
        }
        if status != HorizonStatus::Grazing {
            status = HorizonStatus::Crossing;
        }
    }
    if unresolved {
        events.retain(|e| matches!(e.kind, UpperTransit | LowerTransit));
        status = HorizonStatus::Unresolved;
    }
    events.sort_by(|a, b| a.elapsed_seconds.total_cmp(&b.elapsed_seconds));
    Ok((status, events))
}

#[cfg(test)]
mod tests {
    use super::{
        HorizonStatus::{AlwaysAbove, AlwaysBelow, Crossing, Unresolved},
        LocalEventKind::*,
        *,
    };

    fn analytic(f: impl Fn(f64) -> f64) -> (HorizonStatus, Vec<LocalEvent>) {
        search(DAYSEC, false, |t| {
            let h = f(t);
            Ok(Sample {
                t,
                east: 0.,
                altitude: h,
                residual: h,
                tt: t,
                limited: false,
            })
        })
        .unwrap()
    }

    #[test]
    fn two_contacts_between_samples_or_a_single_touch() {
        for t0 in [1., 12_345., DAYSEC - 1.] {
            let h = |t: f64| ((t - t0) / 1000.).powi(2);
            let (status, e) = analytic(|t| h(t) - 2.5e-7);
            assert_eq!(status, Crossing);
            assert_eq!(e.len(), 2);
            for (found, (kind, t)) in e.iter().zip([(Set, t0 - 0.5), (Rise, t0 + 0.5)]) {
                assert_eq!(found.kind, kind);
                assert!((found.elapsed_seconds - t).abs() < 0.00051);
            }
            for extra in [-1e-10, 0., 1e-10] {
                let (status, e) = analytic(|t| extra - h(t));
                assert_eq!(status, HorizonStatus::Grazing);
                assert_eq!(e.len(), 1);
                assert_eq!(e[0].kind, Grazing);
                assert!((e[0].elapsed_seconds - t0).abs() < 0.00051);
            }
        }
    }

    #[test]
    fn half_open_day_and_degenerate_intervals() {
        for (f, kind) in [(1., Rise), (-1., Set)] {
            let (status, e) = analytic(|t| f * t);
            assert_eq!(status, Crossing);
            assert_eq!((e.len(), e[0].kind, e[0].elapsed_seconds), (1, kind, 0.));
        }
        assert_eq!(analytic(|t| t - DAYSEC), (AlwaysBelow, vec![]));
        assert_eq!(analytic(|_| 0.), (Unresolved, vec![]));
        assert_eq!(analytic(|_| 1.), (AlwaysAbove, vec![]));
    }
}
