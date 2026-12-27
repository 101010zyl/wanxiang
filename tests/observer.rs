//! DE440s and Skyfield 1.55 cross-checks from docs/observer.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body, De440s, Epoch, PolarMotion, Site},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn low_moon_at_two_heights_and_in_the_southern_hemisphere() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let instant = DateTime::parse_from_rfc3339("2024-01-01T14:00:00Z").unwrap();
    let epoch = Epoch::new(instant, 0.008615642, 69.175384358).unwrap();
    let geocentric = epoch.luminaries(Some(&kernel)).unwrap();
    assert!((geocentric.moon.tropical_deg - 162.8913661993).abs() < 1e-9);

    let cases = [
        (
            [121.5, 31.2, 0.],
            [166.220490990, 9.129300111, 80.131456870, 1.338832459],
            404674.990495,
            1.34985047054,
        ),
        (
            [121.5, 31.2, 5000.],
            [166.221102741, 9.128931364, 80.131456880, 1.338124791],
            404674.873482,
            1.34985008022,
        ),
        (
            [-58.5, -31.2, 5000.],
            [164.655144860, 10.060658513, 279.863285295, -3.141489214],
            405167.492946,
            1.35149328188,
        ),
    ];
    for ([east_deg, latitude_deg, height_m], angles, range, time) in cases {
        let site = Site {
            east_deg,
            latitude_deg,
            height_m,
        };
        let moon = epoch
            .observe(&kernel, Body::Moon, site, PolarMotion::ZERO)
            .unwrap();
        assert_eq!(moon.body, Body::Moon);
        assert!(!moon.solar_deflection_limited);
        assert_eq!(moon.polar_motion, PolarMotion::ZERO);
        let actual = [
            moon.right_ascension_deg,
            moon.declination_deg,
            moon.azimuth_deg.unwrap(),
            moon.altitude_deg,
        ];
        for (x, y) in actual.into_iter().zip(angles) {
            assert!((x - y).abs() < 2e-6, "{site:?}: {x} vs {y}");
        }
        assert!((moon.range_km - range).abs() < 0.001);
        assert!((moon.light_time_seconds - time).abs() < 4e-9);
        assert_eq!(moon.light_time_seconds, moon.range_km / 299_792.458);
    }
    assert_eq!(epoch.luminaries(Some(&kernel)).unwrap(), geocentric);
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn solar_limiter_distinguishes_a_background_target_from_the_sun() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    // The straight-line dot products in docs/observer.md bracket the ld floor.
    let site = Site {
        east_deg: 0.,
        latitude_deg: 0.,
        height_m: 0.,
    };
    for (day, expected) in [("04", true), ("05", false)] {
        let t = DateTime::parse_from_rfc3339(&format!("2029-06-{day}T16:24:00Z")).unwrap();
        let epoch = Epoch::new(t, 0., 0.).unwrap();
        for (body, limited) in [(Body::Sun, false), (Body::Uranus, expected)] {
            assert_eq!(
                epoch
                    .observe(&kernel, body, site, PolarMotion::ZERO)
                    .unwrap()
                    .solar_deflection_limited,
                limited
            );
        }
    }
}
