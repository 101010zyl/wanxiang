use super::*;
use wanxiang::{
    astro::{EventKind, LongitudeEvent, zodiac_sign},
    indian::{DashaLord, DashaPeriod, DashaYear, vimshottari},
    western::{AngleMethod, PROGRESSION_YEAR_DAYS, ProgressionMethod, Transit},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Vimshottari {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    year: Year,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Year {
    Gregorian,
    #[serde(rename = "days_360")]
    Days360,
}

fn period(p: DashaPeriod) -> Value {
    let lord = match p.lord {
        DashaLord::Ketu => "ketu",
        DashaLord::Venus => "venus",
        DashaLord::Sun => "sun",
        DashaLord::Moon => "moon",
        DashaLord::Mars => "mars",
        DashaLord::Rahu => "rahu",
        DashaLord::Jupiter => "jupiter",
        DashaLord::Saturn => "saturn",
        DashaLord::Mercury => "mercury",
    };
    json!({"lord":lord,"start_us":p.start_us,"end_us":p.end_us})
}

impl Vimshottari {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let moon = epoch.luminaries(Some(kernel)).map_err(error)?.moon;
        let year = match self.year {
            Year::Gregorian => DashaYear::Gregorian,
            Year::Days360 => DashaYear::Days360,
        };
        let cycle = vimshottari(moon.lahiri_deg, year).ok_or("calculation_error")?;
        result["ephemeris"] = json!("de440s");
        result["moon"] = position(moon);
        result["nakshatra"] = nakshatra(moon)?;
        result["year_seconds"] = json!(year.seconds());
        result["mahadashas"] = Value::Array(
            cycle
                .into_iter()
                .map(|m| {
                    let mut major = period(m.period);
                    major["antardashas"] =
                        Value::Array(m.antardashas.into_iter().map(period).collect());
                    major
                })
                .collect(),
        );
        Ok(result)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Events {
    naif: i32,
    start_tt_seconds: f64,
    end_tt_seconds: f64,
    targets_deg: Vec<f64>,
    #[serde(default)]
    include_signs: bool,
}

pub(super) fn body(naif: i32) -> Result<Body, Code> {
    Ok(match naif {
        10 => Body::Sun,
        301 => Body::Moon,
        199 => Body::Mercury,
        299 => Body::Venus,
        4 => Body::Mars,
        5 => Body::Jupiter,
        6 => Body::Saturn,
        7 => Body::Uranus,
        8 => Body::Neptune,
        9 => Body::Pluto,
        _ => return Err("invalid_event_search"),
    })
}

pub(super) fn row(e: LongitudeEvent) -> Value {
    let kind = match e.kind {
        EventKind::Direct => "direct",
        EventKind::Retrograde => "retrograde",
        EventKind::StationDirect => "station_direct",
        EventKind::StationRetrograde => "station_retrograde",
        EventKind::Grazing => "grazing",
    };
    json!({"kind":kind,"tt_seconds":e.tt_seconds,"longitude_deg":e.longitude_deg})
}

pub(super) fn timeline(mut result: Value, naif: i32, events: Vec<Value>) -> Value {
    result["ephemeris"] = json!("de440s");
    result["naif"] = json!(naif);
    result["events"] = Value::Array(events);
    result
}

impl Events {
    pub(super) fn calculate(self, kernel: &De440s<'_>, lahiri: bool) -> Result<Value, Code> {
        let moving = body(self.naif)?;
        let (start, end) = (self.start_tt_seconds, self.end_tt_seconds);
        let events = if lahiri {
            kernel.lahiri_events(moving, start, end, &self.targets_deg)
        } else {
            kernel.tropical_events(moving, start, end, &self.targets_deg)
        }
        .map_err(error)?;
        let events = events
            .into_iter()
            .map(|e| {
                let mut r = row(e);
                if self.include_signs {
                    r["sign"] = json!(e.entered_sign());
                }
                r
            })
            .collect();
        Ok(timeline(json!({}), self.naif, events))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Transits {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    naif: i32,
    start_tt_seconds: f64,
    end_tt_seconds: f64,
}

impl Transits {
    pub(super) fn western(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, result) = sky_epoch(self.birth)?;
        let hits = epoch
            .western_transits(
                kernel,
                body(self.naif)?,
                self.start_tt_seconds,
                self.end_tt_seconds,
            )
            .map_err(error)?;
        let events = hits.into_iter().map(transit_row).collect();
        Ok(timeline(result, self.naif, events))
    }

    pub(super) fn indian(self, kernel: &De440s<'_>, include_stations: bool) -> Result<Value, Code> {
        let (epoch, result) = sky_epoch(self.birth)?;
        let hits = epoch
            .indian_events(
                kernel,
                body(self.naif)?,
                self.start_tt_seconds,
                self.end_tt_seconds,
            )
            .map_err(error)?;
        let events = hits
            .ingresses
            .into_iter()
            .map(|hit| {
                let mut r = row(hit.event);
                r["sign"] = json!(hit.sign);
                r["from_moon"] = json!(hit.from_moon);
                r
            })
            .collect();
        let mut result = timeline(result, self.naif, events);
        if include_stations {
            result["stations"] = Value::Array(hits.stations.into_iter().map(row).collect());
        }
        Ok(result)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Returns {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    start_tt_seconds: f64,
    end_tt_seconds: f64,
}

impl Returns {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, result) = sky_epoch(self.birth)?;
        let events = epoch
            .solar_returns(kernel, self.start_tt_seconds, self.end_tt_seconds)
            .map_err(error)?;
        Ok(timeline(
            result,
            Body::Sun as i32,
            events.into_iter().map(row).collect(),
        ))
    }
}

fn transit_row(hit: Transit) -> Value {
    let mut r = row(hit.event);
    r["natal_naif"] = json!(hit.natal as i32);
    r["angle_deg"] = json!(hit.angle_deg);
    r
}

#[derive(Clone, Copy, Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Method {
    Secondary,
    SolarArc,
}

impl Method {
    fn resolve(self, birth: Epoch, result: &mut Value) -> ProgressionMethod {
        let (name, method) = match self {
            Method::Secondary => ("secondary", ProgressionMethod::Secondary),
            Method::SolarArc => ("solar_arc", ProgressionMethod::SolarArc),
        };
        result["birth_tt_seconds"] = json!(birth.tt_seconds());
        result["method"] = json!(name);
        result["year_days"] = json!(PROGRESSION_YEAR_DAYS);
        method
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Progressions {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    target_tt_seconds: f64,
    method: Method,
    #[serde(default, deserialize_with = "placements::orb")]
    aspect_orb_deg: Option<f64>,
    #[serde(default, deserialize_with = "some_object")]
    houses: Option<HouseInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HouseInput {
    longitude: f64,
    latitude: f64,
    house_system: placements::System,
    angle_method: AngleKey,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum AngleKey {
    NaibodRa,
    SolarArcMc,
}

impl AngleKey {
    fn resolve(self) -> (&'static str, AngleMethod) {
        match self {
            AngleKey::NaibodRa => ("naibod_ra", AngleMethod::NaibodRa),
            AngleKey::SolarArcMc => ("solar_arc_mc", AngleMethod::SolarArcMc),
        }
    }
}

fn positions(result: &mut Value, chart: &wanxiang::western::Progressions, target: f64) {
    result["ephemeris"] = json!("de440s");
    result["target_tt_seconds"] = json!(target);
    result["progressed_tt_seconds"] = json!(chart.progressed_tt_seconds);
    if let Some(arc) = chart.solar_arc_deg {
        result["solar_arc_deg"] = json!(arc);
    }
    result["bodies"] = Value::Array(
        chart
            .bodies
            .iter()
            .map(|p| {
                json!({
                    "naif":p.body as i32,"natal_deg":p.natal_deg,"tropical_deg":p.tropical_deg,
                    "tropical_deg_per_day":p.tropical_deg_per_day,"sign":zodiac_sign(p.tropical_deg)
                })
            })
            .collect(),
    );
}
fn house_rows(
    result: &mut Value,
    chart: &wanxiang::western::Progressions,
    h: wanxiang::western::ProgressedHouses,
    site: (f64, f64),
    name: &str,
    key: &str,
) -> Result<(), Code> {
    result["houses"] = json!({
        "longitude":site.0, "latitude":site.1,
        "house_system":name, "angle_method":key, "armc_deg":h.armc_deg,
        "obliquity_deg":h.obliquity_deg, "tropical":angles(h.axes),
        "cusps_deg":h.houses.cusps()
    });
    for (i, p) in chart.bodies.iter().enumerate() {
        result["bodies"][i]["house"] = json!(
            h.houses
                .house_of(p.tropical_deg)
                .ok_or("undefined_houses")?
        );
    }

    Ok(())
}

impl Progressions {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let method = self.method.resolve(epoch, &mut result);
        let chart = epoch
            .western_progressions(kernel, self.target_tt_seconds, method)
            .map_err(error)?;
        positions(&mut result, &chart, self.target_tt_seconds);
        if let Some(site) = self.houses {
            let (name, system) = site.house_system.resolve();
            let (key, angle_method) = site.angle_method.resolve();
            let h = epoch
                .progressed_houses(
                    kernel,
                    self.target_tt_seconds,
                    site.longitude,
                    site.latitude,
                    system,
                    angle_method,
                )
                .map_err(error)?;
            let place = (site.longitude, site.latitude);
            house_rows(&mut result, &chart, h, place, name, key)?;
        }
        if let Some(orb) = self.aspect_orb_deg {
            let hits = chart.aspects(orb).map_err(error)?;
            result["aspect_orb_deg"] = json!(orb);
            result["aspects"] = Value::Array(hits.into_iter().map(|pair| {
                let hit = pair.aspect;
                json!({"naif":pair.a as i32, "natal_naif":pair.b as i32,
                    "angle_deg":hit.angle_deg,"orb_deg":hit.orb_deg,"phase":placements::phase(hit.phase)})
            }).collect());
        }
        Ok(result)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProgressionEvents {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    naif: i32,
    start_tt_seconds: f64,
    end_tt_seconds: f64,
    method: Method,
}

impl ProgressionEvents {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let method = self.method.resolve(epoch, &mut result);
        let hits = epoch
            .progression_events(
                kernel,
                body(self.naif)?,
                self.start_tt_seconds,
                self.end_tt_seconds,
                method,
            )
            .map_err(error)?;
        let events = hits
            .into_iter()
            .map(|hit| {
                let mut r = transit_row(hit.contact);
                r["progressed_tt_seconds"] = json!(hit.progressed_tt_seconds);
                r
            })
            .collect();
        Ok(timeline(result, self.naif, events))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProgressedSynastry {
    #[serde(deserialize_with = "object")]
    a: charts::Site,
    #[serde(deserialize_with = "object")]
    b: charts::Site,
    target_tt_seconds: f64,
    method: Method,
    house_system: placements::System,
    angle_method: AngleKey,
    aspect_orb_deg: f64,
}

fn comparison(pair: wanxiang::western::ProgressedSynastry) -> Value {
    let aspects: Vec<_> = pair.aspects.into_iter().map(placements::aspect).collect();
    json!({"aspects":aspects,"overlays":charts::overlays(pair.overlays)})
}

impl ProgressedSynastry {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (name, system) = self.house_system.resolve();
        let (key, angles) = self.angle_method.resolve();
        let target = self.target_tt_seconds;
        let orb = self.aspect_orb_deg;
        let build = |s: charts::Site| -> Result<_, Code> {
            let (birth, mut result) = s.western()?;
            let method = self.method.resolve(birth.epoch, &mut result);
            let c = birth
                .progressed_chart(kernel, target, method, system, angles)
                .map_err(error)?;
            positions(&mut result, &c.positions, target);
            house_rows(
                &mut result,
                &c.positions,
                c.houses,
                (birth.longitude, birth.latitude),
                name,
                key,
            )?;
            Ok((c, result))
        };
        let (a, first) = build(self.a)?;
        let (b, second) = build(self.b)?;
        let ab = comparison(a.to_natal(&b, orb).map_err(error)?);
        let ba = comparison(b.to_natal(&a, orb).map_err(error)?);
        let both = comparison(a.to_progressed(&b, orb).map_err(error)?);
        Ok(
            json!({"ephemeris":"de440s","method":first["method"],"year_days":PROGRESSION_YEAR_DAYS,
            "target_tt_seconds":target,"aspect_orb_deg":orb,
            "a":first,"b":second,"a_to_b":ab,"b_to_a":ba,"both":both}),
        )
    }
}
