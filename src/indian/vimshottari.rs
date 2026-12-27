use super::Nakshatra;

/// Fixed length of a Vimshottari year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashaYear {
    /// Mean Gregorian year of 365.2425 days.
    Gregorian,
    /// Conventional year of 360 days.
    Days360,
}

impl DashaYear {
    /// Seconds per year, counting 86,400 seconds per day.
    pub const fn seconds(self) -> i64 {
        match self {
            Self::Gregorian => 31_556_952,
            Self::Days360 => 31_104_000,
        }
    }
}

/// Vimshottari lords in order from Ashwini.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashaLord {
    /// Descending lunar node, seven years.
    Ketu,
    /// Twenty years.
    Venus,
    /// Six years.
    Sun,
    /// Ten years.
    Moon,
    /// Seven years.
    Mars,
    /// Ascending lunar node, eighteen years.
    Rahu,
    /// Sixteen years.
    Jupiter,
    /// Nineteen years.
    Saturn,
    /// Seventeen years.
    Mercury,
}

const CYCLE: [(DashaLord, i64); 9] = [
    (DashaLord::Ketu, 7),
    (DashaLord::Venus, 20),
    (DashaLord::Sun, 6),
    (DashaLord::Moon, 10),
    (DashaLord::Mars, 7),
    (DashaLord::Rahu, 18),
    (DashaLord::Jupiter, 16),
    (DashaLord::Saturn, 19),
    (DashaLord::Mercury, 17),
];

/// A complete period in signed microseconds relative to birth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashaPeriod {
    /// Ruler of this period.
    pub lord: DashaLord,
    /// Inclusive start, negative before birth.
    pub start_us: i64,
    /// Exclusive end.
    pub end_us: i64,
}

/// One major period and its nine consecutive subperiods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mahadasha {
    /// Full major period.
    pub period: DashaPeriod,
    /// Subperiods starting with the major lord.
    pub antardashas: [DashaPeriod; 9],
}

fn periods(first: usize, mut start_us: i64, unit_us: i64) -> [DashaPeriod; 9] {
    std::array::from_fn(|i| {
        let (lord, years) = CYCLE[(first + i) % 9];
        let end_us = start_us + years * unit_us;
        let period = DashaPeriod {
            lord,
            start_us,
            end_us,
        };
        start_us = end_us;
        period
    })
}

/// One 120-year Vimshottari cycle starting with the full mahadasha
/// containing birth. Pass the Moon's sidereal longitude in degrees.
/// Returns `None` for non-finite values or angles outside `[0, 360)`.
///
/// ```
/// use wanxiang::astro::{DashaLord, DashaYear, vimshottari};
/// let cycle = vimshottari(302.0 + 23.0 / 60.0, DashaYear::Gregorian).unwrap();
/// let sub = cycle[0].antardashas.iter()
///     .find(|p| p.start_us <= 0 && 0 < p.end_us).unwrap();
/// assert_eq!((cycle[0].period.lord, sub.lord), (DashaLord::Mars, DashaLord::Ketu));
/// ```
pub fn vimshottari(moon_deg: f64, year: DashaYear) -> Option<[Mahadasha; 9]> {
    let k = Nakshatra::from_sidereal(moon_deg)?.number() - 1;
    let start = f64::from(k) * 40.0 / 3.0;
    let end = f64::from(k + 1) * 40.0 / 3.0;
    let fraction = (moon_deg - start) / (end - start);
    let first = usize::from(k % 9);
    let year_us = year.seconds() * 1_000_000;
    let duration = CYCLE[first].1 * year_us;
    // Even if the product rounds up, birth must precede the first end.
    let elapsed = ((fraction * duration as f64).floor() as i64).min(duration - 1);
    let majors = periods(first, -elapsed, year_us);
    Some(std::array::from_fn(|i| {
        let period = majors[i];
        let unit = (period.end_us - period.start_us) / 120;
        Mahadasha {
            period,
            antardashas: periods(first + i, period.start_us, unit),
        }
    }))
}
