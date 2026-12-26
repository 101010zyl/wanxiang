use super::{Epoch, Error, advance};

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
        let ascendant = self.axes(longitude, latitude)?.ascendant;
        match system {
            HouseSystem::WholeSign => Houses::whole_sign(ascendant),
            HouseSystem::Equal => Houses::equal(ascendant),
        }
        .ok_or(Error::UndefinedAxes)
    }
}
