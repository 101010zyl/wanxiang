use super::{Body, Chart, Nakshatra, sign_lord};
use Body::*;
use Yoga::*;

/// D1 placement patterns, without strength or cancellation tests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Yoga {
    /// Angular Mars in its own or exaltation sign.
    Ruchaka,
    /// Angular Mercury in its own or exaltation sign.
    Bhadra,
    /// Angular Jupiter in its own or exaltation sign.
    Hamsa,
    /// Angular Venus in its own or exaltation sign.
    Malavya,
    /// Angular Saturn in its own or exaltation sign.
    Shasha,
    /// The second sign from the Moon is occupied and the twelfth is empty.
    Sunapha,
    /// The twelfth sign from the Moon is occupied and the second is empty.
    Anapha,
    /// Both signs adjacent to the Moon are occupied.
    Durudhara,
    /// The second sign from the Sun is occupied and the twelfth is empty.
    Vesi,
    /// The twelfth sign from the Sun is occupied and the second is empty.
    Vosi,
    /// Both signs adjacent to the Sun are occupied.
    Ubhayachari,
}

/// One match and the bodies that establish it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct YogaMatch {
    /// Placement rule satisfied.
    pub yoga: Yoga,
    /// The angular planet alone, or the Moon or Sun followed by the
    /// occupants of its adjacent signs in [Chart::bodies] order.
    pub bodies: Vec<Body>,
}

// Chart order, with the corresponding Mahapurusha and exaltation sign.
const PLANETS: [(Body, Yoga, u8); 5] = [
    (Mercury, Bhadra, 6),
    (Venus, Malavya, 12),
    (Mars, Ruchaka, 10),
    (Jupiter, Hamsa, 4),
    (Saturn, Shasha, 7),
];

impl Chart {
    /// Angular matches in chart order, then at most one lunar and one
    /// solar match. Only Mercury through Saturn count as occupants.
    pub fn yogas(&self) -> Vec<YogaMatch> {
        let at = |body| self.placement(body).unwrap().placement.nakshatra;
        matches(
            self.ascendant.nakshatra,
            at(Moon),
            at(Sun),
            PLANETS.map(|(body, ..)| at(body)),
        )
    }
}

fn matches(
    asc: Nakshatra,
    moon: Nakshatra,
    sun: Nakshatra,
    planets: [Nakshatra; 5],
) -> Vec<YogaMatch> {
    let mut hits = Vec::new();
    for ((body, yoga, exaltation), p) in PLANETS.into_iter().zip(planets) {
        if matches!(p.rashi_house(asc), 1 | 4 | 7 | 10)
            && (sign_lord(p.rashi()) == body || p.rashi() == exaltation)
        {
            hits.push(YogaMatch {
                yoga,
                bodies: vec![body],
            });
        }
    }
    for (reference, start, second, twelfth, both) in [
        (Moon, moon, Sunapha, Anapha, Durudhara),
        (Sun, sun, Vesi, Vosi, Ubhayachari),
    ] {
        let mut bodies = vec![reference];
        let (mut in_second, mut in_twelfth) = (false, false);
        for ((body, ..), p) in PLANETS.into_iter().zip(planets) {
            match p.rashi_house(start) {
                2 => in_second = true,
                12 => in_twelfth = true,
                _ => continue,
            }
            bodies.push(body);
        }
        let yoga = match (in_second, in_twelfth) {
            (true, true) => both,
            (true, false) => second,
            (false, true) => twelfth,
            (false, false) => continue,
        };
        hits.push(YogaMatch { yoga, bodies });
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(n: u8) -> Nakshatra {
        Nakshatra::from_quarter(9 * (n - 1) + 1).unwrap()
    }

    #[test]
    fn mahapurusha_for_each_sign_and_ascendant() {
        // Rao §11.4. Angular signs have the same modality as the ascendant.
        for asc in 1..=12 {
            for s in 1..=12 {
                let p = sign(s);
                let expected: Vec<_> = [
                    (Mercury, Bhadra, matches!(s, 3 | 6)),
                    (Venus, Malavya, matches!(s, 2 | 7 | 12)),
                    (Mars, Ruchaka, matches!(s, 1 | 8 | 10)),
                    (Jupiter, Hamsa, matches!(s, 4 | 9 | 12)),
                    (Saturn, Shasha, matches!(s, 7 | 10 | 11)),
                ]
                .into_iter()
                .filter(|&(_, _, eligible)| eligible && s % 3 == asc % 3)
                .map(|(body, yoga, _)| YogaMatch {
                    yoga,
                    bodies: vec![body],
                })
                .collect();
                assert_eq!(matches(sign(asc), p, p, [p; 5]), expected);
            }
        }
    }

    #[test]
    fn five_planets_on_either_side_of_each_luminary() {
        // Brihat Jataka 13.3–4. Put both lights together and keep all
        // five planets outside the angular houses to isolate the two rules.
        for s in 1..=12 {
            let light = sign(s);
            let next = sign(s % 12 + 1);
            let prev = sign(if s == 1 { 12 } else { s - 1 });
            let other = sign((s + 1) % 12 + 1);
            let mut counts = [0; 4];
            for mut n in 0..243 {
                let mut occupants = Vec::new();
                let planets = [Mercury, Venus, Mars, Jupiter, Saturn].map(|body| {
                    let p = [other, next, prev][n % 3];
                    n /= 3;
                    if p != other {
                        occupants.push(body);
                    }
                    p
                });
                let hits = matches(light, light, light, planets);
                let names: Vec<_> = hits.iter().map(|h| h.yoga).collect();
                match names.as_slice() {
                    [Sunapha, Vesi] if !planets.contains(&prev) => counts[0] += 1,
                    [Anapha, Vosi] if !planets.contains(&next) => counts[1] += 1,
                    [Durudhara, Ubhayachari]
                        if planets.contains(&prev) && planets.contains(&next) =>
                    {
                        counts[2] += 1
                    }
                    [] if occupants.is_empty() => counts[3] += 1,
                    _ => panic!("unexpected {hits:?} around sign {s} with {planets:?}"),
                };
                for (hit, reference) in hits.iter().zip([Moon, Sun]) {
                    assert_eq!(hit.bodies[0], reference);
                    assert_eq!(hit.bodies[1..], occupants);
                }
            }
            assert_eq!(counts, [31, 31, 180, 1]);
        }
    }

    #[test]
    fn adjacent_luminaries_do_not_count_each_other() {
        assert!(matches(sign(1), sign(12), sign(1), [sign(5); 5]).is_empty());
    }

    #[test]
    fn angular_and_adjacent_matches_can_share_planets() {
        // Gemini rising. Mercury in Virgo is angular and twelfth from
        // the Libra Moon. Venus in Pisces is second from the Aquarius Sun.
        let hits = matches(sign(3), sign(7), sign(11), [6, 12, 8, 9, 10].map(sign));
        let rows: Vec<_> = hits.iter().map(|h| (h.yoga, h.bodies.as_slice())).collect();
        assert_eq!(
            rows,
            [
                (Bhadra, &[Mercury][..]),
                (Malavya, &[Venus]),
                (Hamsa, &[Jupiter]),
                (Durudhara, &[Moon, Mercury, Mars]),
                (Ubhayachari, &[Sun, Venus, Saturn]),
            ]
        );
    }
}
