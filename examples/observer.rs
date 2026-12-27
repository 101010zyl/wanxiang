//! Airless Moon center at one WGS84 site. See docs/observer.md.
use wanxiang::{
    DateTime,
    astro::{Body, De440s, Epoch, PolarMotion, Site},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read(std::env::var("DE440S")?)?;
    let kernel = De440s::new(&bytes)?;
    let instant = DateTime::parse_from_rfc3339("2024-01-01T14:00:00Z")?;
    // Rounded DUT1 and TT−UT1 from Skyfield 1.55's built-in timescale.
    let epoch = Epoch::new(instant, 0.008615642, 69.175384358)?;
    let site = Site {
        east_deg: 121.5,
        latitude_deg: 31.2,
        height_m: 0.,
    };
    let moon = epoch.observe(&kernel, Body::Moon, site, PolarMotion::ZERO)?;
    println!("Moon at {instant}, zero polar motion approximation");
    println!(
        "RA {:.8}°, Dec {:+.8}° (true equator and equinox of date)",
        moon.right_ascension_deg, moon.declination_deg
    );
    match moon.azimuth_deg {
        Some(az) => println!("Azimuth {az:.8}° east from north"),
        None => println!("Azimuth undefined"),
    }
    println!(
        "Airless altitude {:+.8}°, range {:.3} km, light time {:.9} s",
        moon.altitude_deg, moon.range_km, moon.light_time_seconds
    );
    Ok(())
}
