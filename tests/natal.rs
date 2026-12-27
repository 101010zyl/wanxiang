//! Composition checks against the examples in docs/{luminaries,nakshatra,nodes}.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body::*, De440s, Epoch, estimate_time},
    indian::{self, Nakshatra, NodeModel},
    western::{self, AspectPhase, HouseSystem},
};

#[test]
fn each_division_uses_its_own_rising_sign() {
    // Rao §6.2.9, example 16, with Gemini rising in D1 and Capricorn in D9.
    let asc = Nakshatra::from_sidereal(71.).unwrap();
    let p = indian::Placement::new(Nakshatra::from_sidereal(229.).unwrap(), asc);
    assert_eq!((p.d1_sign, p.d1_house), (8, 6));
    assert_eq!((p.d9_sign, p.d9_house), (9, 12));
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn tropical_houses_and_ordered_aspect_pairs() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    let chart = western::Chart::new(epoch, &kernel, 0., 51.5, HouseSystem::Equal).unwrap();
    assert_eq!(chart.bodies().len(), 10);
    assert_eq!(chart.axes.ascendant, chart.houses.cusps()[0]);
    // Moon at 223.32°, rising degree 24.29°. See docs/astronomy.md.
    let moon = chart.placement(Moon).unwrap();
    assert_eq!((moon.sign, moon.house), (8, 7));
    // Skyfield longitudes in tests/luminaries.rs give separations of
    // 120.03°, 91.49° and 61.63° within 2° of a major aspect.
    let hits = chart.aspects(2.).unwrap();
    assert_eq!(
        hits.iter()
            .map(|p| (p.a, p.b, p.aspect.angle_deg))
            .collect::<Vec<_>>(),
        [(Sun, Saturn, 120), (Moon, Uranus, 90), (Venus, Neptune, 60)]
    );
    assert!(hits.iter().all(|p| p.aspect.phase == AspectPhase::Applying));
    assert!(chart.aspects(0.).unwrap().is_empty());
    assert_eq!(chart.aspects(-1.), Err(Error::InvalidAspect));
    assert_eq!(
        western::Chart::new(epoch, &kernel, 0., 75., HouseSystem::Placidus),
        Err(Error::UndefinedHouses)
    );
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn lahiri_chart_changes_only_the_nodes_when_switching_models() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let birth = DateTime::parse_from_rfc3339("2023-10-31T00:00:00Z").unwrap();
    let t = estimate_time(birth).unwrap();
    let epoch = Epoch::new(birth, t.ut1_minus_clock_seconds, t.delta_t_seconds).unwrap();
    let chart = |model| indian::Chart::new(epoch, &kernel, 0., 51.5, model).unwrap();
    let mean = chart(NodeModel::Mean);
    let true_nodes = chart(NodeModel::True);
    assert_eq!(mean.bodies(), true_nodes.bodies());
    assert_eq!(mean.ascendant, true_nodes.ascendant);
    assert_eq!((mean.ascendant.d1_house, mean.ascendant.d9_house), (1, 1));
    assert_eq!(
        mean.bodies()
            .iter()
            .map(|g| g.planet.body)
            .collect::<Vec<_>>(),
        [Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn]
    );
    assert!(mean.placement(Uranus).is_none());
    assert_eq!(mean.graha_drishti(Neptune).count(), 0);
    let mars = mean.placement(Mars).unwrap().placement;
    let rays = mean.graha_drishti(Mars).collect::<Vec<_>>();
    assert_eq!(rays.len(), 3);
    for (d, count) in rays.into_iter().zip([4, 7, 8]) {
        assert_eq!(d.count, count);
        assert_eq!(d.sign, (mars.d1_sign + count - 2) % 12 + 1);
        assert_eq!(d.house, (mars.d1_house + count - 2) % 12 + 1);
    }
    // Rahu at 359.97° vs 0.69° in docs/nodes.md, Ketu opposite.
    assert_eq!((mean.rahu.d1_sign, mean.rahu.d9_sign), (12, 12));
    assert_eq!((mean.ketu.d1_sign, mean.ketu.d9_sign), (6, 6));
    assert_eq!((true_nodes.rahu.d1_sign, true_nodes.rahu.d9_sign), (1, 1));
    assert_eq!((true_nodes.ketu.d1_sign, true_nodes.ketu.d9_sign), (7, 7));
}
