use super::Body;
use crate::astro::{SolarDay, distance};
use chrono::{Datelike, NaiveDate};

/// Temporal strength of one classical planet, in virupas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KalaBala {
    /// Diurnal or nocturnal strength at the apparent solar hour.
    pub nathonnata: f64,
    /// Strength from lunar phase, doubled for the Moon.
    pub paksha: f64,
    /// Third of daylight or darkness, always 60 for Jupiter.
    pub tribhaga: f64,
    /// Lord of the 360-day year.
    pub abda: f64,
    /// Lord of the 30-day month.
    pub masa: f64,
    /// Lord of the weekday at the last sunrise.
    pub vara: f64,
    /// Lord of the hour counted from sunrise.
    pub hora: f64,
    /// Declination strength, doubled for the Sun.
    pub ayana: f64,
    /// Signed transfer from planetary wars.
    pub yuddha: f64,
}

impl KalaBala {
    fn through_hora(self) -> f64 {
        self.nathonnata
            + self.paksha
            + self.tribhaga
            + self.abda
            + self.masa
            + self.vara
            + self.hora
    }

    /// Sum of all nine terms in virupas.
    pub fn total(self) -> f64 {
        self.through_hora() + self.ayana + self.yuddha
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct KalaClock {
    pub(super) day: SolarDay,
    pub(super) tt_seconds: f64,
}

impl KalaClock {
    fn third_lord(self) -> Body {
        use Body::*;
        let day = self.day;
        let (start, end, lords) = if self.tt_seconds < day.sunset_tt_seconds {
            (
                day.sunrise_tt_seconds,
                day.sunset_tt_seconds,
                [Mercury, Sun, Saturn],
            )
        } else {
            (
                day.sunset_tt_seconds,
                day.next_sunrise_tt_seconds,
                [Moon, Venus, Mars],
            )
        };
        // Compare in TT seconds from this interval's start. Adding daylight
        // to a rounded fraction of the night can move a boundary one ulp.
        let elapsed = 3. * (self.tt_seconds - start);
        let length = end - start;
        if elapsed < length {
            lords[0]
        } else if elapsed < 2. * length {
            lords[1]
        } else {
            lords[2]
        }
    }

    fn time_lords(self) -> [Body; 4] {
        use Body::*;
        let week = [Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn];
        // Raman §63 counts the epoch Wednesday as day one.
        let epoch = NaiveDate::from_ymd_opt(1827, 5, 2).unwrap();
        let days = (self.day.sunrise_date - epoch).num_days() + 1;
        let lord = |period| week[(3 + days.div_euclid(period) * period).rem_euclid(7) as usize];
        let day = self.day.sunrise_date.weekday().num_days_from_sunday() as usize;
        // Each hora advances five places in weekday order.
        let hours = (self.tt_seconds - self.day.sunrise_tt_seconds) / 3600.;
        let hour = (day + 5 * hours.floor() as usize) % 7;
        [lord(360), lord(30), week[day], week[hour]]
    }
}

pub(super) fn kala_bala(
    clock: KalaClock,
    bodies: [Body; 7],
    longitudes: [f64; 7],
    declinations: [f64; 7],
    benefics: [bool; 7],
    sthana_dig: [f64; 7],
) -> [KalaBala; 7] {
    use Body::*;
    let longitude = |body| longitudes[bodies.iter().position(|&b| b == body).unwrap()];
    let phase = distance(longitude(Moon), longitude(Sun)).abs() / 3.;
    let day = clock.day.apparent_hour.min(24. - clock.day.apparent_hour) * 5.;
    let third = clock.third_lord();
    let [year, month, weekday, hour] = clock.time_lords();
    let mut scores = std::array::from_fn(|i| {
        let body = bodies[i];
        let paksha = if benefics[i] { phase } else { 60. - phase };
        let decl = match body {
            Moon | Saturn => -declinations[i],
            Mercury => declinations[i].abs(),
            _ => declinations[i],
        };
        let award = |lord, points| if body == lord { points } else { 0. };
        KalaBala {
            nathonnata: match body {
                Sun | Jupiter | Venus => day,
                Mercury => 60.,
                _ => 60. - day,
            },
            paksha: if body == Moon { 2. * paksha } else { paksha },
            tribhaga: award(third, 60.) + award(Jupiter, 60.),
            abda: award(year, 15.),
            masa: award(month, 30.),
            vara: award(weekday, 45.),
            hora: award(hour, 60.),
            ayana: (24. + decl) * if body == Sun { 2.5 } else { 1.25 },
            yuddha: 0.,
        }
    });

    // Raman §§76–77. Each pair uses the same pre-war totals, excluding ayana.
    let discs = bodies.map(|body| match body {
        Mars => 9.4_f64,
        Mercury => 6.6,
        Jupiter => 190.4,
        Venus => 16.6,
        Saturn => 158.,
        _ => 0.,
    });
    for i in 0..7 {
        for j in i + 1..7 {
            let gap = distance(longitudes[j], longitudes[i]);
            if discs[i] == 0. || discs[j] == 0. || gap == 0. || gap.abs() >= 1. {
                continue;
            }
            let a = sthana_dig[i] + scores[i].through_hora();
            let b = sthana_dig[j] + scores[j].through_hora();
            let transfer = ((a - b) / (discs[i] - discs[j])).abs().copysign(gap);
            scores[i].yuddha += transfer;
            scores[j].yuddha -= transfer;
        }
    }
    scores
}

#[cfg(test)]
mod tests {
    use super::*;
    use Body::*;

    fn clock(hours_since_sunrise: f64) -> KalaClock {
        KalaClock {
            day: SolarDay {
                sunrise_date: NaiveDate::from_ymd_opt(1918, 10, 16).unwrap(),
                sunrise_tt_seconds: 0.,
                sunset_tt_seconds: 12. * 3600.,
                next_sunrise_tt_seconds: 24. * 3600.,
                apparent_hour: 14. + 1. / 3.,
            },
            tt_seconds: hours_since_sunrise * 3600.,
        }
    }

    #[test]
    fn calendar_and_hora_boundaries() {
        // Raman examples 23–26 and 31, day 33,405, ninth hora of Wednesday.
        assert_eq!(clock(8.1).time_lords(), [Saturn, Mercury, Mercury, Moon]);
        let mut c = clock(0.);
        // Inclusive day 33,480 is a multiple of both 360 and 30.
        c.day.sunrise_date = NaiveDate::from_ymd_opt(1918, 12, 29).unwrap();
        assert_eq!(c.time_lords(), [Saturn, Sun, Sun, Sun]);
        c.day.sunrise_date = c.day.sunrise_date.succ_opt().unwrap();
        assert_eq!(c.time_lords(), [Mars, Mars, Moon, Moon]);
        c.tt_seconds = 3600.;
        assert_eq!(c.time_lords()[3], Saturn);
    }

    #[test]
    fn thirds_begin_at_each_boundary() {
        let mut c = clock(0.);
        c.day.sunset_tt_seconds = 15. * 3600.;
        let lords = [Mercury, Sun, Saturn, Moon, Venus, Mars];
        for (i, hour) in [0., 5., 10., 15., 18., 21.].into_iter().enumerate() {
            c.tt_seconds = hour * 3600.;
            assert_eq!(c.third_lord(), lords[i]);
            if i > 0 {
                c.tt_seconds = c.tt_seconds.next_down();
                assert_eq!(c.third_lord(), lords[i - 1]);
            }
        }
    }

    #[test]
    fn folded_phase_and_signed_declination() {
        let scores = kala_bala(
            clock(8.1),
            [Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn],
            [350., 20., 80., 90., 120., 150., 175.],
            [-8., 28., 4., -12., -4., 8., -8.],
            [false, true, false, true, true, true, false],
            [0.; 7],
        );
        assert_eq!(
            scores.map(|s| s.paksha),
            [50., 20., 50., 10., 10., 10., 50.]
        );
        assert_eq!(scores.map(|s| s.ayana), [40., -5., 35., 45., 25., 40., 40.]);
        assert_eq!(scores.map(|s| s.tribhaga), [0., 0., 0., 0., 60., 0., 60.]);
        // 14:20 apparent is 145 degrees from midnight.
        assert!((scores[0].total() - (145. / 3. + 50. + 40.)).abs() < 1e-12);
        assert!((scores[1].total() - (35. / 3. + 20. + 60. - 5.)).abs() < 1e-12);
        assert_eq!(scores[3].total(), 60. + 10. + 30. + 45. + 45.);
    }

    #[test]
    fn war_crosses_zero_and_excludes_luminaries_ties_and_one_degree() {
        let scores = kala_bala(
            clock(8.1),
            [Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn],
            [0., 90., 0.25, 359.75, 90., 91., 91.],
            [0., 0., -12., 8., 0., 0., 0.],
            [false, true, true, true, false, true, false],
            [0., 0., 10., 20., 0., 0., 0.],
        );
        // Mercury has 60 + 30 + 30 + 45 + 10, Venus has 145/3 + 30 + 20.
        let gain = (175. - (145. / 3. + 50.)) / (16.6 - 6.6);
        assert!((scores[3].yuddha - gain).abs() < 1e-12);
        assert_eq!(scores[2].yuddha, -scores[3].yuddha);
        for i in [0, 1, 4, 5, 6] {
            assert_eq!(scores[i].yuddha, 0.);
        }
    }

    #[test]
    fn simultaneous_wars_use_initial_strengths() {
        let wars = |mars, saturn| {
            kala_bala(
                clock(0.),
                [Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn],
                [90., 180., 60., 30., mars, 150., saturn],
                [0.; 7],
                [false, true, true, true, false, true, false],
                [0.; 7],
            )
            .map(|s| s.yuddha)
        };
        // Mars beats Jupiter, Jupiter beats Saturn. The outer pair is 1.5° apart.
        let first = wars(149.25, 160.);
        let second = wars(140., 150.75);
        let both = wars(149.25, 150.75);
        assert!(both[4] > 0. && both[6] < 0.);
        for i in 0..7 {
            assert_eq!(both[i], first[i] + second[i]);
        }
    }
}
