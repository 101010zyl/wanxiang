//! Horizon events checked against the center track at and around contacts.
#![cfg(feature = "astro")]
use wanxiang::{
    DateTime, Error, NaiveDate,
    astro::{
        Body, DayClock, De440s, EopSample, Epoch, Horizon, HorizonStatus, LocalEventKind::*,
        PolarMotion, Site, estimate_time,
    },
};

const ESTIMATE: DayClock = DayClock::Estimate(PolarMotion::ZERO);
fn site(east_deg: f64, latitude_deg: f64) -> Site {
    Site {
        east_deg,
        latitude_deg,
        height_m: 0.,
    }
}

fn kernel() -> De440s<'static> {
    De440s::from_owned(std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap()).unwrap()
}

#[test]
#[ignore = "supply DE440S"]
fn midnight_and_near_zenith() {
    let k = kernel();
    for (day, s, kind) in [
        ("2022-12-22", site(0., 90.), Rise),
        ("2024-06-21", site(-179.54654110839832, 45.), Grazing),
        ("2024-06-21", site(120., 0.), Rise),
    ] {
        let midnight = DateTime::parse_from_rfc3339(&format!("{day}T00:00:00Z")).unwrap();
        let altitude = |t| {
            let dt = estimate_time(t).unwrap();
            Epoch::new(t, dt.ut1_minus_clock_seconds, dt.delta_t_seconds)
                .unwrap()
                .observe(&k, Body::Sun, s, PolarMotion::ZERO)
                .unwrap()
                .altitude_deg
        };
        let h = altitude(midnight);
        let second = wanxiang::TimeDelta::seconds(1);
        assert!(altitude(midnight - second) < h);
        assert_eq!(altitude(midnight + second) > h, kind == Rise);
        let search = |d| {
            k.local_events(d, Body::Sun, s, ESTIMATE, Horizon::center(h))
                .unwrap()
        };
        let date = midnight.date_naive();
        let first = search(date).events[0];
        assert_eq!((first.kind, first.elapsed_seconds), (kind, 0.));
        assert!(
            search(date.pred_opt().unwrap())
                .events
                .iter()
                .all(|e| e.elapsed_seconds < 86399.99)
        );
    }
    // On either side of the transit the center drops below the selected threshold.
    let day = k
        .local_events(
            "2024-06-21".parse().unwrap(),
            Body::Sun,
            site(-179.546618, 23.4382),
            ESTIMATE,
            Horizon::center(89.9999),
        )
        .unwrap();
    assert_eq!(day.status, HorizonStatus::Crossing);
    assert_eq!(
        day.events[..3].iter().map(|e| e.kind).collect::<Vec<_>>(),
        [Rise, UpperTransit, Set]
    );
    assert!(day.events[1].altitude_deg > 89.9999 && day.events[2].elapsed_seconds < 0.1);
}

#[test]
#[ignore = "supply DE440S"]
fn leap_interval_and_invalid_coverage() {
    let k = kernel();
    let rec = |mjd, dut1_seconds| EopSample {
        mjd,
        dut1_seconds,
        polar_motion: PolarMotion::ZERO,
        dut1_predicted: false,
        polar_motion_predicted: false,
    };
    let date: NaiveDate = "2016-12-31".parse().unwrap();
    let today = rec(57753, -0.4077601);
    let tomorrow = rec(57754, 0.5912821);
    let find = |next, rule| {
        k.local_events(
            date,
            Body::Sun,
            site(0.86, 0.),
            DayClock::Iers {
                today,
                tomorrow: next,
            },
            rule,
        )
    };
    let airless = Horizon::center(0.);
    // Shift longitude so that the lower transit occurs in the inserted second.
    let d = find(tomorrow, airless).unwrap();
    let last = d.events.last().unwrap();
    assert_eq!(d.duration_seconds, 86401.);
    assert_eq!(last.kind, LowerTransit);
    assert!((86400.0..86401.).contains(&last.elapsed_seconds));
    assert_eq!(
        wanxiang::astro::clock_from_tt(last.tt_seconds),
        Err(Error::LeapSecond)
    );
    assert_eq!(find(today, airless), Err(Error::OutsideEop));
    assert_eq!(find(rec(57754, -0.1), airless), Err(Error::InvalidDut1));
    for h in [
        Horizon::center(f64::NAN),
        Horizon::center(-91.),
        Horizon {
            radius_km: -1.,
            ..airless
        },
        Horizon {
            refraction_deg: f64::INFINITY,
            ..airless
        },
    ] {
        assert_eq!(find(tomorrow, h), Err(Error::InvalidEventSearch));
    }
}

#[test]
#[ignore = "supply DE440S"]
fn polar_day_night_and_solar_limb() {
    let k = kernel();
    let solstice = "2024-06-21".parse().unwrap();
    for (lat, expected) in [
        (90., HorizonStatus::AlwaysAbove),
        (-90., HorizonStatus::AlwaysBelow),
    ] {
        let d = k
            .local_events(
                solstice,
                Body::Sun,
                site(0., lat),
                ESTIMATE,
                Horizon::center(0.),
            )
            .unwrap();
        assert_eq!(d.status, expected);
        assert!(d.events.is_empty());
    }
    let times = |rule| {
        k.local_events(solstice, Body::Sun, site(0., 51.5), ESTIMATE, rule)
            .unwrap()
            .events
            .into_iter()
            .filter(|e| matches!(e.kind, Rise | Set))
            .map(|e| e.elapsed_seconds)
            .collect::<Vec<_>>()
    };
    let center = times(Horizon::center(0.));
    let limb = times(Horizon {
        radius_km: 695700.,
        refraction_deg: 34. / 60.,
        altitude_deg: 0.,
    });
    let twilight = times(Horizon::center(-6.));
    assert!(twilight[0] < limb[0] && limb[0] < center[0]);
    assert!(twilight[1] > limb[1] && limb[1] > center[1]);
}

#[test]
#[ignore = "supply DE440S"]
fn polar_moon_three_crossings() {
    let k = kernel();
    let place = site(132.763, 88.889);
    let date = "2024-01-16".parse().unwrap();
    let day = k
        .local_events(date, Body::Moon, place, ESTIMATE, Horizon::center(0.))
        .unwrap();
    let contacts: Vec<_> = day
        .events
        .iter()
        .filter(|e| matches!(e.kind, Rise | Set))
        .collect();
    // Check the four opposite signs on the original track, not a second event solver.
    let inst = DateTime::parse_from_rfc3339("2024-01-16T00:00:00Z").unwrap();
    let bounds = [49400, 49600, 50000, 50200];
    for (i, &offset) in bounds.iter().enumerate() {
        let t = inst + wanxiang::TimeDelta::seconds(offset);
        let c = estimate_time(t).unwrap();
        let e = Epoch::new(t, c.ut1_minus_clock_seconds, c.delta_t_seconds).unwrap();
        let alt = e
            .observe(&k, Body::Moon, place, PolarMotion::ZERO)
            .unwrap()
            .altitude_deg;
        assert_eq!(alt > 0., i % 2 == 1);
    }
    assert_eq!(contacts.len(), 3);
    for ((e, pair), kind) in contacts
        .iter()
        .zip(bounds.windows(2))
        .zip([Rise, Set, Rise])
    {
        assert_eq!(e.kind, kind);
        assert!((pair[0] as f64..pair[1] as f64).contains(&e.elapsed_seconds));
    }
}
