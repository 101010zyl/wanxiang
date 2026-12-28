//! Compare the offline extraction tool and both pinned readers. See docs/luminaries.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body, DayClock, De440s, Epoch, Horizon, PolarMotion, Site, StateCenter, StateTarget},
};

#[test]
#[ignore = "supply DE440S and Python 3"]
fn civil_subset() {
    let path = std::env::var_os("DE440S").unwrap();
    let original = std::fs::read(&path).unwrap();
    assert!(De440s::from_civil_subset(&original).is_err());
    let full = De440s::from_owned(original).unwrap();
    let result = std::process::Command::new("python3")
        .args(["-B", "-c"])
        .arg(concat!(
            "import sys\n",
            "from pathlib import Path\n",
            "from tools.civil_subset import civil_subset\n",
            "sys.stdout.buffer.write(civil_subset(Path(sys.argv[1]).read_bytes()))",
        ))
        .arg(path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut bytes = result.stdout;
    assert!(De440s::new(&bytes).is_err());
    assert!(De440s::from_civil_subset(&bytes[1..]).is_err());
    let subset = De440s::from_civil_subset(&bytes).unwrap().into_owned();
    for i in [0, 8, bytes.len() / 2, bytes.len() - 1] {
        bytes[i] ^= 1;
        assert!(matches!(
            De440s::from_civil_subset(&bytes),
            Err(Error::InvalidEphemeris)
        ));
        bytes[i] ^= 1;
    }

    // The retained 4-day Earth/Moon records bound the common interval.
    let first = -3_156_408_000.0_f64;
    let stop = 1_673_006_400.0_f64;
    let ssb = StateCenter::SolarSystemBarycenter;
    for et in [first.next_down(), stop, stop.next_up(), f64::NAN] {
        assert_eq!(
            subset.geometric_positions([], ssb, et),
            Err(Error::OutsideEphemeris)
        );
        for target in [StateTarget::Earth, StateTarget::Body(Body::Sun)] {
            assert_eq!(
                subset.geometric_state(target, ssb, et),
                Err(Error::OutsideEphemeris)
            );
        }
    }
    let time = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let planets = Epoch::new(time, 0., 0.).unwrap().planets(&full).unwrap();
    let bodies = planets.map(|p| StateTarget::Body(p.body));
    let join = -43_200.0_f64;
    for et in [
        first,
        first.next_up(),
        join.next_down(),
        join,
        join.next_up(),
        stop.next_down(),
    ] {
        for target in std::iter::once(StateTarget::Earth).chain(bodies) {
            assert_eq!(
                subset.geometric_state(target, ssb, et).unwrap(),
                full.geometric_state(target, ssb, et).unwrap()
            );
        }
    }
    for (label, correction) in [
        ("1900-01-01T00:00:00+23:59", -86_399.0),
        ("2052-12-31T23:59:59-23:59", 86_399.0),
    ] {
        let time = DateTime::parse_from_rfc3339(label).unwrap();
        let epoch = Epoch::new(time, correction, correction).unwrap();
        let planets = epoch.planets(&full).unwrap();
        assert_eq!(epoch.planets(&subset).unwrap(), planets);
        let site = Site {
            east_deg: -180.,
            latitude_deg: -45.,
            height_m: 1000.,
        };
        for planet in planets {
            let events = |kernel: &De440s<'_>| {
                kernel
                    .local_events(
                        time.date_naive(),
                        planet.body,
                        site,
                        DayClock::Estimate(PolarMotion::ZERO),
                        Horizon::center(0.),
                    )
                    .unwrap()
            };
            assert_eq!(events(&full), events(&subset));
            assert_eq!(
                epoch
                    .observe(&subset, planet.body, site, PolarMotion::ZERO)
                    .unwrap(),
                epoch
                    .observe(&full, planet.body, site, PolarMotion::ZERO)
                    .unwrap()
            );
        }
    }
}
