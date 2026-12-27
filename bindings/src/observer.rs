use super::{
    Code, Corrections, De440s, Epoch, SkyInput, Zone, error, instant_fields, local_time, object,
    resolve, sky_clock, some_object, timeline,
};
use serde::Deserialize;
use serde_json::{Value, json};
use wanxiang::astro::{EopSample, PolarMotion, Site, earth_orientation};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    local: String,
    zone: Zone,
    naif: i32,
    longitude: f64,
    latitude: f64,
    height_m: f64,
    orientation: Orientation,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Orientation {
    Estimate(#[serde(deserialize_with = "object")] Pole),
    Explicit(#[serde(deserialize_with = "object")] Explicit),
    Iers(#[serde(deserialize_with = "object")] Iers),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pole {
    xp_arcsec: f64,
    yp_arcsec: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Explicit {
    xp_arcsec: f64,
    yp_arcsec: f64,
    ut1_minus_clock_seconds: f64,
    delta_t_seconds: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Iers {
    source_sha256: String,
    #[serde(deserialize_with = "object")]
    today: Sample,
    #[serde(default, deserialize_with = "some_object")]
    tomorrow: Option<Sample>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    mjd: i32,
    dut1_seconds: f64,
    xp_arcsec: f64,
    yp_arcsec: f64,
    dut1_predicted: bool,
    polar_motion_predicted: bool,
}

impl From<Sample> for EopSample {
    fn from(s: Sample) -> Self {
        Self {
            mjd: s.mjd,
            dut1_seconds: s.dut1_seconds,
            polar_motion: PolarMotion {
                xp_arcsec: s.xp_arcsec,
                yp_arcsec: s.yp_arcsec,
            },
            dut1_predicted: s.dut1_predicted,
            polar_motion_predicted: s.polar_motion_predicted,
        }
    }
}

impl Orientation {
    fn at(self, local: String, zone: Zone) -> Result<(Epoch, PolarMotion, Value), Code> {
        let (pole, corrections) = match self {
            Self::Iers(i) => {
                if i.source_sha256.len() != 64
                    || !i.source_sha256.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err("invalid_request");
                }
                let t = resolve(local_time(&local)?, zone)?;
                let o = earth_orientation(t, i.today.into(), i.tomorrow.map(Into::into))
                    .map_err(error)?;
                let epoch = Epoch::new(t, o.dut1_seconds, o.delta_t_seconds).map_err(error)?;
                let mut result = instant_fields(t);
                result["time_model"] = json!("iers");
                result["ut1_minus_clock_seconds"] = json!(o.dut1_seconds);
                result["delta_t_seconds"] = json!(o.delta_t_seconds);
                result["iers"] = json!({
                    "source_sha256": i.source_sha256, "mjd": o.mjd, "fraction": o.fraction,
                    "tai_minus_utc_seconds": o.tai_minus_utc_seconds,
                    "dut1_predicted": o.dut1_predicted, "polar_motion_predicted": o.polar_motion_predicted
                });
                return Ok((epoch, o.polar_motion, result));
            }
            Self::Estimate(p) => (p, None),
            Self::Explicit(e) => (
                Pole {
                    xp_arcsec: e.xp_arcsec,
                    yp_arcsec: e.yp_arcsec,
                },
                Some(Corrections {
                    ut1_minus_clock_seconds: e.ut1_minus_clock_seconds,
                    delta_t_seconds: e.delta_t_seconds,
                }),
            ),
        };
        let (_, epoch, result) = sky_clock(SkyInput {
            local,
            zone,
            corrections,
        })?;
        Ok((
            epoch,
            PolarMotion {
                xp_arcsec: pole.xp_arcsec,
                yp_arcsec: pole.yp_arcsec,
            },
            result,
        ))
    }
}

impl Input {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let body = timeline::body(self.naif).map_err(|_| "invalid_request")?;
        let site = Site {
            east_deg: self.longitude,
            latitude_deg: self.latitude,
            height_m: self.height_m,
        };
        let (epoch, pole, mut result) = self.orientation.at(self.local, self.zone)?;
        let o = epoch.observe(kernel, body, site, pole).map_err(error)?;
        result["ephemeris"] = json!("de440s");
        result["naif"] = json!(o.body as i32);
        result["tt_seconds"] = json!(epoch.tt_seconds());
        result["xp_arcsec"] = json!(pole.xp_arcsec);
        result["yp_arcsec"] = json!(pole.yp_arcsec);
        result["station"] =
            json!({"position_km":o.station.position_km, "velocity_km_s":o.station.velocity_km_s});
        result["solar_deflection_limited"] = json!(o.solar_deflection_limited);
        result["right_ascension_deg"] = json!(o.right_ascension_deg);
        result["declination_deg"] = json!(o.declination_deg);
        result["azimuth_deg"] = json!(o.azimuth_deg);
        result["altitude_deg"] = json!(o.altitude_deg);
        result["range_km"] = json!(o.range_km);
        result["light_time_seconds"] = json!(o.light_time_seconds);
        Ok(result)
    }
}
