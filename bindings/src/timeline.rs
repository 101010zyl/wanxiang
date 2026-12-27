use super::*;
use wanxiang::{
    astro::{EventKind, LongitudeEvent},
    indian::{DashaLord, DashaPeriod, DashaYear, vimshottari},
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

fn body(naif: i32) -> Result<Body, Code> {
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

fn row(e: LongitudeEvent) -> Value {
    let kind = match e.kind {
        EventKind::Direct => "direct",
        EventKind::Retrograde => "retrograde",
        EventKind::StationDirect => "station_direct",
        EventKind::StationRetrograde => "station_retrograde",
        EventKind::Grazing => "grazing",
    };
    json!({"kind":kind,"tt_seconds":e.tt_seconds,"longitude_deg":e.longitude_deg})
}

fn timeline(mut result: Value, naif: i32, events: Vec<Value>) -> Value {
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
        let events = hits
            .into_iter()
            .map(|hit| {
                let mut r = row(hit.event);
                r["natal_naif"] = json!(hit.natal as i32);
                r["angle_deg"] = json!(hit.angle_deg);
                r
            })
            .collect();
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
