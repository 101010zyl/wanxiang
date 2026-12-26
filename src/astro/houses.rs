use super::{Axes, Epoch, Error, advance, wrap};
use std::f64::consts::PI;

/// Aries (1) through Pisces (12) for a longitude in `[0, 360)` degrees.
/// The caller chooses the zodiac origin.
pub fn zodiac_sign(longitude: f64) -> Option<u8> {
    if !(0.0..360.0).contains(&longitude) {
        return None;
    }
    Some((longitude / 30.0) as u8 + 1)
}

/// Houses measured along the ecliptic in increasing longitude.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HouseSystem {
    /// House 1 starts at the beginning of the rising sign.
    WholeSign,
    /// House 1 starts at the ascendant.
    Equal,
    /// Trisect diurnal and nocturnal semi-arcs. Undefined at the polar circles and beyond.
    Placidus,
}

/// Twelve consecutive house starts, numbered from the first house.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Houses([f64; 12]);

impl Houses {
    /// Whole-sign cusps for a rising longitude in `[0, 360)` degrees.
    pub fn whole_sign(ascendant: f64) -> Option<Self> {
        Self::equal(f64::from(zodiac_sign(ascendant)? - 1) * 30.0)
    }

    /// Equal-house cusps for a rising longitude in `[0, 360)` degrees.
    pub fn equal(ascendant: f64) -> Option<Self> {
        if !(0.0..360.0).contains(&ascendant) {
            return None;
        }
        Some(Self(std::array::from_fn(|i| {
            advance(ascendant, i as f64 * 30.0)
        })))
    }

    /// Starting longitudes in degrees. Index zero corresponds to house 1.
    pub fn cusps(&self) -> &[f64; 12] {
        &self.0
    }

    /// One-based house for a longitude in the same zodiac in `[0, 360)`.
    /// A point exactly at a returned cusp belongs to the house starting there.
    pub fn house_of(&self, longitude: f64) -> Option<u8> {
        if !(0.0..360.0).contains(&longitude) {
            return None;
        }
        self.0.iter().enumerate().find_map(|(i, &start)| {
            let end = self.0[(i + 1) % 12];
            let inside = if start < end {
                start <= longitude && longitude < end
            } else {
                start <= longitude || longitude < end
            };
            inside.then_some(i as u8 + 1)
        })
    }
}

impl Epoch {
    /// Tropical house cusps for the same east longitude and geodetic
    /// latitude as [Epoch::axes]. Requires a defined ascendant.
    pub fn houses(
        self,
        longitude: f64,
        latitude: f64,
        system: HouseSystem,
    ) -> Result<Houses, Error> {
        let axes = self.axes(longitude, latitude)?;
        match system {
            HouseSystem::WholeSign => Houses::whole_sign(axes.ascendant),
            HouseSystem::Equal => Houses::equal(axes.ascendant),
            HouseSystem::Placidus => {
                let local = self.gast + longitude.to_radians();
                placidus(axes, local, self.tilt, latitude)
            }
        }
        .ok_or(Error::UndefinedHouses)
    }
}

fn placidus(axes: Axes, local: f64, tilt: f64, latitude_deg: f64) -> Option<Houses> {
    let margin = 90.0 - tilt.to_degrees() - latitude_deg.abs();
    if margin <= 0.0 {
        return None;
    }
    // tan φ tan ε, keeping the distance inside the polar circle before rounding.
    let y = latitude_deg.to_radians().sin() * tilt.sin();
    let k = y / (y.abs() + margin.to_radians().sin());
    // At right ascension local + t the diurnal semi-arc D satisfies
    // cos D = −k sin(local + t). Solve 3t = mD + nπ on the eastern half.
    let cusp = |m: f64, n: f64| {
        let (mut lo, mut hi) = (0.0, PI);
        for _ in 0..60 {
            let t = (lo + hi) / 2.0;
            let d = (-k * (local + t).sin()).acos();
            if 3.0 * t < m * d + n * PI {
                lo = t;
            } else {
                hi = t;
            }
        }
        let (s, c) = (local + (lo + hi) / 2.0).sin_cos();
        wrap(s.atan2(c * tilt.cos()).to_degrees())
    };
    let mut starts = [0.0; 12];
    starts[0] = axes.ascendant;
    starts[3] = axes.imum_coeli;
    starts[6] = axes.descendant;
    starts[9] = axes.midheaven;
    for (i, value) in [
        (10, cusp(1., 0.)),
        (11, cusp(2., 0.)),
        (1, cusp(2., 1.)),
        (2, cusp(1., 2.)),
    ] {
        starts[i] = value;
        starts[(i + 6) % 12] = advance(value, 180.);
    }
    // A nearly grazing horizon can collapse distinct cusps at machine precision.
    let mut wraps = 0;
    for (i, &start) in starts.iter().enumerate() {
        let end = starts[(i + 1) % 12];
        if start == end {
            return None;
        }
        wraps += usize::from(start > end);
    }
    (wraps == 1).then_some(Houses(starts))
}
