use super::*;
use wanxiang::astro::{Body, DashaLord, DashaPeriod, DashaYear, EventKind, vimshottari};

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
}

impl Events {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let body = match self.naif {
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
        };
        let events = kernel
            .tropical_events(
                body,
                self.start_tt_seconds,
                self.end_tt_seconds,
                &self.targets_deg,
            )
            .map_err(error)?;
        let rows: Vec<_> = events
            .into_iter()
            .map(|e| {
                let kind = match e.kind {
                    EventKind::Direct => "direct",
                    EventKind::Retrograde => "retrograde",
                    EventKind::StationDirect => "station_direct",
                    EventKind::StationRetrograde => "station_retrograde",
                    EventKind::Grazing => "grazing",
                };
                json!({"kind":kind,"tt_seconds":e.tt_seconds,"longitude_deg":e.longitude_deg})
            })
            .collect();
        Ok(json!({"ephemeris":"de440s","naif":self.naif,"events":rows}))
    }
}
