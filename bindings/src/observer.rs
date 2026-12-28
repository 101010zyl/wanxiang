use super::{
    Code, Corrections, De440s, Epoch, SkyInput, Zone, error, instant_fields, local_time, object,
    resolve, sky_clock, some_object, timeline,
};
use serde::Deserialize;
use serde_json::{Value, json};
use wanxiang::astro::{
    DayClock, EopSample, Horizon, HorizonStatus, LocalEventKind, PolarMotion, Site,
    earth_orientation,
};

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

impl Iers {
    fn validate_source(&self) -> Result<(), Code> {
        if self.source_sha256.len() != 64
            || !self.source_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("invalid_request");
        }
        Ok(())
    }
}

impl Orientation {
    fn at(self, local: String, zone: Zone) -> Result<(Epoch, PolarMotion, Value), Code> {
        let (pole, corrections) = match self {
            Self::Iers(i) => {
                i.validate_source()?;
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Events {
    date: String,
    naif: i32,
    longitude: f64,
    latitude: f64,
    height_m: f64,
    orientation: Orientation,
    altitude_deg: f64,
    refraction_deg: f64,
    radius_km: f64,
}

impl Events {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let date: super::NaiveDate = self.date.parse().map_err(|_| "invalid_date")?;
        if date.to_string() != self.date {
            return Err("invalid_date");
        }
        let body = timeline::body(self.naif).map_err(|_| "invalid_request")?;
        let site = Site {
            east_deg: self.longitude,
            latitude_deg: self.latitude,
            height_m: self.height_m,
        };
        let horizon = Horizon {
            altitude_deg: self.altitude_deg,
            refraction_deg: self.refraction_deg,
            radius_km: self.radius_km,
        };
        let mut result = json!({"date":self.date, "naif":self.naif, "ephemeris":"de440s"});
        let clock = match self.orientation {
            Orientation::Estimate(p) => DayClock::Estimate(PolarMotion {
                xp_arcsec: p.xp_arcsec,
                yp_arcsec: p.yp_arcsec,
            }),
            Orientation::Iers(i) => {
                i.validate_source()?;
                let today = i.today;
                let tomorrow = i.tomorrow.ok_or("outside_eop")?;
                result["iers"] = json!({
                    "source_sha256": i.source_sha256, "mjd": today.mjd,
                    "dut1_predicted": today.dut1_predicted || tomorrow.dut1_predicted,
                    "polar_motion_predicted": today.polar_motion_predicted || tomorrow.polar_motion_predicted,
                });
                DayClock::Iers {
                    today: today.into(),
                    tomorrow: tomorrow.into(),
                }
            }
            Orientation::Explicit(_) => return Err("invalid_request"),
        };
        let day = kernel
            .local_events(date, body, site, clock, horizon)
            .map_err(error)?;
        result["time_model"] = json!(day.time_model.map(super::model_name).unwrap_or("iers"));
        result["duration_seconds"] = json!(day.duration_seconds);
        result["status"] = json!(match day.status {
            HorizonStatus::AlwaysAbove => "always_above",
            HorizonStatus::AlwaysBelow => "always_below",
            HorizonStatus::Crossing => "crossing",
            HorizonStatus::Grazing => "grazing",
            HorizonStatus::Unresolved => "unresolved",
        });
        result["events"] = Value::Array(day.events.iter().map(|e| {
            let kind = match e.kind {
                LocalEventKind::Rise => "rise",
                LocalEventKind::Set => "set",
                LocalEventKind::Grazing => "grazing",
                LocalEventKind::UpperTransit => "upper_transit",
                LocalEventKind::LowerTransit => "lower_transit",
            };
            json!({
                "kind":kind, "elapsed_seconds":e.elapsed_seconds, "tt_seconds":e.tt_seconds,
                "altitude_deg":e.altitude_deg, "solar_deflection_limited":e.solar_deflection_limited
            })
        }).collect());
        Ok(result)
    }
}
