//! Longitude geometry and the full D1 counts in docs/aspects.md.
#![cfg(feature = "astro")]
use wanxiang::{
    Error,
    astro::{AspectPhase::*, Body, Nakshatra, major_aspect},
};

#[test]
fn major_angles_both_arcs_and_inclusive_orbs() {
    for target in [0_u16, 60, 90, 120, 180] {
        for arc in [target, 360 - target] {
            let b = f64::from((arc + 25) % 360);
            let exact = major_aspect(25., 1., b, 1., 0.).unwrap().unwrap();
            assert_eq!(
                (exact.angle_deg, exact.orb_deg, exact.phase),
                (target, 0., Exact)
            );
            for side in [-1., 1.] {
                let x = b + side * 6.;
                let hit = major_aspect(25., 0., x, -side, 6.).unwrap().unwrap();
                assert_eq!(
                    (hit.angle_deg, hit.orb_deg, hit.phase),
                    (target, 6., Applying)
                );
                assert_eq!(major_aspect(x, -side, 25., 0., 6.), Ok(Some(hit)));
                assert_eq!(major_aspect(25., 0., x, -side, 6_f64.next_down()), Ok(None));
                assert_eq!(
                    major_aspect(25., 0., x, side, 6.).unwrap().unwrap().phase,
                    Separating
                );
            }
        }
    }
}

#[test]
fn relative_motion_at_the_seam_and_station() {
    // Two retrograde bodies. The second moves faster toward the first.
    let pair = major_aspect(359., -1., 1., -2., 2.).unwrap().unwrap();
    assert_eq!((pair.orb_deg, pair.phase), (2., Applying));
    for rate in [-1e-5, 0., 1e-5] {
        assert_eq!(
            major_aspect(1., 0., 180., rate, 1.).unwrap().unwrap().phase,
            Unresolved
        );
    }
    assert_eq!(
        major_aspect(1., 0., 180., 1e-5_f64.next_up(), 1.)
            .unwrap()
            .unwrap()
            .phase,
        Applying
    );
    assert_eq!(major_aspect(0., 0., 15., 1., 10.), Ok(None));
}

#[test]
fn tiny_origin_offset_survives_subtraction() {
    // The raw span rounds to 90° although the inputs are less than 90° apart.
    let x = 2_f64.powi(-50);
    assert_eq!(major_aspect(x, 0., 90., 1., 0.), Ok(None));
    let hit = major_aspect(x, 0., 90., 1., 1.).unwrap().unwrap();
    assert_eq!((hit.orb_deg, hit.phase), (x, Applying));
    assert_eq!(major_aspect(x, 0., 84., 1., 6.), Ok(None));
}

#[test]
fn invalid_input_is_distinct_from_no_aspect() {
    for x in [f64::NAN, f64::INFINITY, -1., 360.] {
        assert_eq!(major_aspect(0., 1., x, 1., 2.), Err(Error::InvalidAspect));
        assert_eq!(major_aspect(x, 1., 0., 1., 2.), Err(Error::InvalidAspect));
    }
    for orb in [f64::NAN, -1., 10_f64.next_up()] {
        assert_eq!(
            major_aspect(0., 1., 90., 1., orb),
            Err(Error::InvalidAspect)
        );
    }
    assert_eq!(
        major_aspect(0., f64::MAX, 0., -f64::MAX, 0.),
        Err(Error::InvalidAspect)
    );
}

fn sign(n: u8) -> Nakshatra {
    Nakshatra::from_sidereal(f64::from(n - 1) * 30.).unwrap()
}

#[test]
fn full_drishti_targets_are_directional() {
    // Rao §10.2, Example 34 and the Taurus / Capricorn example.
    let targets = |body: Body, n| {
        body.graha_drishti(sign(n), sign(1))
            .map(|d| d.sign)
            .collect::<Vec<_>>()
    };
    assert_eq!(targets(Body::Jupiter, 3), [7, 9, 11]);
    assert_eq!(targets(Body::Mars, 5), [8, 11, 12]);
    assert_eq!(targets(Body::Saturn, 9), [11, 3, 6]);
    assert!(targets(Body::Jupiter, 2).contains(&10));
    assert!(!targets(Body::Saturn, 10).contains(&2));
}

#[test]
fn d1_whole_sign_counts_from_each_ascendant() {
    use Body::*;
    for (body, counts) in [
        (Sun, &[7][..]),
        (Moon, &[7]),
        (Mercury, &[7]),
        (Venus, &[7]),
        (Mars, &[4, 7, 8]),
        (Jupiter, &[5, 7, 9]),
        (Saturn, &[3, 7, 10]),
        (Uranus, &[]),
        (Neptune, &[]),
        (Pluto, &[]),
    ] {
        for source in 1..=12 {
            for asc in 1..=12 {
                let rays: Vec<_> = body.graha_drishti(sign(source), sign(asc)).collect();
                assert_eq!(rays.len(), counts.len());
                for (ray, &n) in rays.iter().zip(counts) {
                    assert_eq!(ray.count, n);
                    assert_eq!(
                        ray.sign,
                        (1..=12)
                            .cycle()
                            .skip_while(|&s| s != source)
                            .nth(usize::from(n - 1))
                            .unwrap()
                    );
                    assert_eq!(ray.house, sign(ray.sign).rashi_house(sign(asc)));
                }
            }
        }
    }
}
