use super::{
    Chart, Graha, KalaBala, NodeModel,
    kala::{KalaClock, kala_bala},
};
use crate::{
    Error,
    astro::{
        Axes,
        Body::{self, *},
        De440s, Epoch, SolarDay, distance, wrap,
    },
};

/// Positional strength in virupas. See docs/shadbala.md for the conventions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SthanaBala {
    /// Distance from the point of deepest debilitation.
    pub uchcha: f64,
    /// Dignities in seven divisions.
    pub saptavargaja: f64,
    /// Parities of D1 and D9.
    pub ojayugma: f64,
    /// Angular, succedent or cadent D1 house.
    pub kendradi: f64,
    /// Position within one of three ten-degree sections.
    pub drekkana: f64,
}

impl SthanaBala {
    /// Sum of the five positional terms.
    pub fn total(self) -> f64 {
        self.uchcha + self.saptavargaja + self.ojayugma + self.kendradi + self.drekkana
    }
}

/// Six strengths for one classical planet, in virupas (60 per rupa).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanetStrength {
    /// The classical planet.
    pub body: Body,
    /// Sidereal longitude used for sign and aspect calculations.
    pub lahiri_deg: f64,
    /// Apparent declination, north positive.
    pub declination_deg: f64,
    /// Polarity used for phase and aspect scores.
    pub benefic: bool,
    /// Positional strength.
    pub sthana: SthanaBala,
    /// Directional strength.
    pub dig: f64,
    /// Temporal strength.
    pub kala: KalaBala,
    /// Motional strength. The luminaries are already counted in Kala.
    pub chesta: f64,
    /// Natural strength.
    pub naisargika: f64,
    /// Signed contribution of aspects received.
    pub drik: f64,
    /// Raman's comparison threshold.
    pub required_virupas: f64,
}

impl PlanetStrength {
    /// Sum including the signed aspect term and any war transfer.
    pub fn total_virupas(self) -> f64 {
        self.sthana.total()
            + self.dig
            + self.kala.total()
            + self.chesta
            + self.naisargika
            + self.drik
    }

    /// Total in rupas.
    pub fn rupas(self) -> f64 {
        self.total_virupas() / 60.
    }

    /// Total relative to this body's comparison threshold.
    pub fn ratio(self) -> f64 {
        self.total_virupas() / self.required_virupas
    }
}

/// Raman-style sixfold strength of the classical planets.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadbala {
    /// Local day used for temporal strengths.
    pub clock: SolarDay,
    /// Lahiri axes used for directional strength.
    pub axes: Axes,
    /// Sun, Moon, Mercury, Venus, Mars, Jupiter and Saturn.
    pub bodies: [PlanetStrength; 7],
}

fn positional(chart: &Chart, p: &Graha) -> SthanaBala {
    // Deep debilitation longitude, D1 mulatrikona sign and favored decan.
    let (low, root, decan) = match p.planet.body {
        Sun => (190., 5, 1),
        Moon => (213., 2, 3),
        Mercury => (345., 6, 2),
        Venus => (177., 7, 3),
        Mars => (118., 1, 1),
        Jupiter => (275., 9, 1),
        Saturn => (20., 11, 2),
        _ => unreachable!(),
    };
    let a = p.placement;
    let mut saptavargaja = 0.;
    for d in [1, 2, 3, 7, 9, 12, 30] {
        // Same sign lords and D1 relationships as Vimsopaka, different scale.
        saptavargaja += if d == 1 && a.d1_sign == root {
            45.
        } else {
            match chart.division_score(p, d).points {
                20 => 30.,
                18 => 22.5,
                15 => 15.,
                10 => 7.5,
                7 => 3.75,
                5 => 1.875,
                _ => unreachable!(),
            }
        };
    }
    let lon = p.planet.position.lahiri_deg;
    let parity = u8::from(!matches!(p.planet.body, Moon | Venus));
    SthanaBala {
        uchcha: distance(lon, low).abs() / 3.,
        saptavargaja,
        ojayugma: 15.
            * f64::from(u8::from(a.d1_sign % 2 == parity) + u8::from(a.d9_sign % 2 == parity)),
        kendradi: match a.d1_house % 3 {
            1 => 60.,
            2 => 30.,
            _ => 15.,
        },
        drekkana: if (lon as u16 / 10) % 3 + 1 == decan {
            15.
        } else {
            0.
        },
    }
}

fn directional(body: Body, lon: f64, axes: Axes) -> f64 {
    let weak = match body {
        Sun | Mars => axes.imum_coeli,
        Moon | Venus => axes.midheaven,
        Jupiter | Mercury => axes.descendant,
        Saturn => axes.ascendant,
        _ => unreachable!(),
    };
    distance(lon, weak).abs() / 3.
}

// Raman §§110–115, forward arc from the aspecting planet to the receiver.
pub(super) fn aspect(body: Body, x: f64) -> f64 {
    let base = match x {
        30.0..60.0 => (x - 30.) / 2.,
        60.0..90.0 => x - 45.,
        90.0..120.0 => (180. - x) / 2.,
        120.0..150.0 => 150. - x,
        150.0..180.0 => 2. * (x - 150.),
        180.0..300.0 => (300. - x) / 2.,
        _ => 0.,
    };
    let extra = match (body, x) {
        (Mars, 90.0..120.0 | 210.0..240.0) => 15.,
        (Jupiter, 120.0..150.0 | 240.0..270.0) => 30.,
        (Saturn, 60.0..90.0 | 270.0..300.0) => 45.,
        _ => 0.,
    };
    base + extra
}

fn chesta(mean: f64, true_deg: f64, fast: f64) -> f64 {
    let mid = mean + distance(true_deg, mean) / 2.;
    distance(fast, mid).abs() / 3.
}

impl Epoch {
    /// Calculate sixfold strength at east longitude and geodetic latitude
    /// in degrees. Requires a complete [Epoch::solar_day].
    pub fn shadbala(
        self,
        kernel: &De440s<'_>,
        longitude: f64,
        latitude: f64,
    ) -> Result<Shadbala, Error> {
        let chart = Chart::new(self, kernel, longitude, latitude, NodeModel::Mean)?;
        let clock = self.solar_day(kernel, longitude, latitude)?;
        let planets: &[Graha; 7] = chart.bodies().try_into().expect("seven classical bodies");
        let ids = planets.map(|p| p.planet.body);
        let lons = planets.map(|p| p.planet.position.lahiri_deg);
        let tilt = self.obliquity_deg().to_radians();
        let dec = planets.map(|p| p.planet.position.equatorial(tilt).1.to_degrees());
        let phase = wrap(lons[1] - lons[0]);
        let waxing = phase > 0. && phase <= 180.;
        let mercury = !planets.iter().any(|p| {
            let malefic =
                matches!(p.planet.body, Sun | Mars | Saturn) || (p.planet.body == Moon && !waxing);
            malefic && p.placement.d1_sign == planets[2].placement.d1_sign
        });
        let benefic = [false, waxing, mercury, true, false, true, false];
        let sthana = planets.map(|p| positional(&chart, &p));
        let dig: [f64; 7] = std::array::from_fn(|i| directional(ids[i], lons[i], chart.axes));
        let kala = kala_bala(
            KalaClock {
                day: clock,
                tt_seconds: self.tt_seconds(),
            },
            ids,
            lons,
            dec,
            benefic,
            std::array::from_fn(|i| sthana[i].total() + dig[i]),
        );
        let [sun, mercury, venus, mars, jupiter, saturn] = self.mean_longitudes();
        let motion = [
            0.,
            0.,
            chesta(sun, lons[2], mercury),
            chesta(sun, lons[3], venus),
            chesta(mars, lons[4], sun),
            chesta(jupiter, lons[5], sun),
            chesta(saturn, lons[6], sun),
        ];
        let bodies = std::array::from_fn(|i| {
            let mut drik = 0.;
            for j in 0..7 {
                let value = aspect(ids[j], wrap(lons[i] - lons[j]));
                drik += if benefic[j] { value } else { -value };
            }
            PlanetStrength {
                body: ids[i],
                lahiri_deg: lons[i],
                declination_deg: dec[i],
                benefic: benefic[i],
                sthana: sthana[i],
                dig: dig[i],
                kala: kala[i],
                chesta: motion[i],
                naisargika: 60. * [7., 6., 3., 5., 2., 4., 1.][i] / 7.,
                drik: drik / 4.,
                required_virupas: [300., 360., 420., 330., 300., 390., 300.][i],
            }
        });
        Ok(Shadbala {
            clock,
            axes: chart.axes,
            bodies,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_and_special_aspect_edges() {
        for (deg, expected) in [
            (0., 0.),
            (30., 0.),
            (60., 15.),
            (90., 45.),
            (120., 30.),
            (150., 0.),
            (180., 60.),
            (300., 0.),
            (359., 0.),
        ] {
            assert_eq!(aspect(Sun, deg), expected);
        }
        for (body, starts, extra) in [
            (Mars, [90_f64, 210.], 15.),
            (Jupiter, [120., 240.], 30.),
            (Saturn, [60., 270.], 45.),
        ] {
            for start in starts {
                let end = start + 30.;
                for (deg, bonus) in [
                    (start.next_down(), 0.),
                    (start, extra),
                    (end.next_down(), extra),
                    (end, 0.),
                ] {
                    assert_eq!(aspect(body, deg), aspect(Sun, deg) + bonus);
                }
            }
        }
        assert_eq!(aspect(Saturn, 80.), 80.);
    }

    #[test]
    fn motional_arc_uses_the_near_midpoint() {
        // Raman, examples 49–51. Jupiter's mean and true positions
        // straddle 75.46°, with mean Sun at 181.23°.
        assert!((chesta(66.91, 84.01, 181.23) - 105.77 / 3.).abs() < 1e-12);
        assert_eq!(chesta(350., 10., 180.), 60.);
        assert_eq!(chesta(10., 350., 0.), 0.);
    }

    #[test]
    fn weakest_angles_and_their_opposites() {
        let axes = Axes::from_angles(355., 230.);
        for (body, weak) in [
            (Sun, 50.),
            (Moon, 230.),
            (Mercury, 175.),
            (Venus, 230.),
            (Mars, 50.),
            (Jupiter, 175.),
            (Saturn, 355.),
        ] {
            assert_eq!(directional(body, weak, axes), 0.);
            assert_eq!(directional(body, wrap(weak + 180.), axes), 60.);
        }
    }

    #[test]
    #[ignore = "supply the original DE440s file via DE440S"]
    fn raman_positional_example() {
        use crate::{
            DateTime,
            indian::{Nakshatra, Placement},
        };
        // Seed the chart, then replace the inputs used by Sthana with
        // the whole-degree positions from Raman examples 9–13.
        let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
        let kernel = De440s::new(&bytes).unwrap();
        let t = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
        let mut chart = Chart::new(
            Epoch::new(t, 0., 0.).unwrap(),
            &kernel,
            0.,
            0.,
            NodeModel::Mean,
        )
        .unwrap();
        let asc = Nakshatra::from_sidereal(298.).unwrap();
        for (p, lon) in chart
            .bodies
            .iter_mut()
            .zip([181., 311., 181., 171., 229., 84., 124.])
        {
            p.planet.position.lahiri_deg = lon;
            p.placement = Placement::new(Nakshatra::from_sidereal(lon).unwrap(), asc);
        }
        let s = positional(&chart, &chart.bodies[0]);
        assert_eq!(
            [s.uchcha, s.saptavargaja, s.ojayugma, s.kendradi, s.drekkana],
            [3., 90., 30., 60., 15.]
        );
        assert_eq!(s.total(), 198.);
    }
}
