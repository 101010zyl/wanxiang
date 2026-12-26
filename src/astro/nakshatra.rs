/// A nakshatra and its pada in the 27 equal divisions of the sidereal zodiac.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Nakshatra(u8);

impl Nakshatra {
    /// Classify a sidereal ecliptic longitude in degrees. Returns `None` outside
    /// `[0, 360)` or for non-finite input. Each pada includes its starting
    /// boundary, rounded once to the nearest `f64`.
    ///
    /// ```
    /// use wanxiang::{DateTime, astro::{Epoch, Nakshatra}};
    /// let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z")?;
    /// let axes = Epoch::new(birth, 0.355, 63.829)?.lahiri_axes(0.0, 51.5)?;
    /// let n = Nakshatra::from_sidereal(axes.ascendant).unwrap();
    /// assert_eq!((n.number(), n.name(), n.pada()), (1, "Ashwini", 1));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_sidereal(degrees: f64) -> Option<Self> {
        if !(0.0..360.0).contains(&degrees) {
            return None;
        }
        // Scaling can round across a boundary. Compare in degrees at the nearest edge.
        let k = (degrees * 3.0 / 10.0).round() as u8;
        let edge = f64::from(k) * 10.0 / 3.0;
        Some(Self(if degrees < edge { k - 1 } else { k }))
    }

    /// One-based nakshatra number, from Ashwini (1) to Revati (27).
    pub const fn number(self) -> u8 {
        self.0 / 4 + 1
    }

    /// One-based quarter within this nakshatra, from 1 to 4.
    pub const fn pada(self) -> u8 {
        self.0 % 4 + 1
    }

    /// Romanized display name. Use [Self::number] to identify the nakshatra.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 27] = [
            "Ashwini",
            "Bharani",
            "Krittika",
            "Rohini",
            "Mrigashira",
            "Ardra",
            "Punarvasu",
            "Pushya",
            "Ashlesha",
            "Magha",
            "Purva Phalguni",
            "Uttara Phalguni",
            "Hasta",
            "Chitra",
            "Swati",
            "Vishakha",
            "Anuradha",
            "Jyeshtha",
            "Mula",
            "Purva Ashadha",
            "Uttara Ashadha",
            "Shravana",
            "Dhanishtha",
            "Shatabhisha",
            "Purva Bhadrapada",
            "Uttara Bhadrapada",
            "Revati",
        ];
        NAMES[usize::from(self.number() - 1)]
    }
}
