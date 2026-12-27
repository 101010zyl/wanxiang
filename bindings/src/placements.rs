use super::*;
use wanxiang::{
    indian,
    sensitivity::ChangeKind,
    western::{self, AspectPhase, HouseSystem},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Western {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    longitude: f64,
    latitude: f64,
    house_system: System,
    #[serde(default, deserialize_with = "orb")]
    aspect_orb_deg: Option<f64>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
pub(super) enum System {
    WholeSign,
    Equal,
    Placidus,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Indian {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    longitude: f64,
    latitude: f64,
    node_model: Nodes,
    #[serde(default)]
    graha_drishti: bool,
    #[serde(default)]
    yogas: bool,
    #[serde(default)]
    vimsopaka: bool,
    #[serde(default)]
    divisions: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Nodes {
    Mean,
    True,
}

pub(super) fn orb<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    f64::deserialize(d).map(Some)
}

pub(super) fn phase(value: AspectPhase) -> &'static str {
    match value {
        AspectPhase::Exact => "exact",
        AspectPhase::Applying => "applying",
        AspectPhase::Separating => "separating",
        AspectPhase::Unresolved => "unresolved",
    }
}

pub(super) fn aspect(pair: western::AspectPair) -> Value {
    let hit = pair.aspect;
    json!({"a_naif":pair.a as i32, "b_naif":pair.b as i32,
        "angle_deg":hit.angle_deg,"orb_deg":hit.orb_deg,"phase":phase(hit.phase)})
}

impl System {
    pub(super) fn resolve(self) -> (&'static str, HouseSystem) {
        match self {
            System::WholeSign => ("whole_sign", HouseSystem::WholeSign),
            System::Equal => ("equal", HouseSystem::Equal),
            System::Placidus => ("placidus", HouseSystem::Placidus),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BirthChanges {
    start_tt_seconds: f64,
    end_tt_seconds: f64,
    longitude: f64,
    latitude: f64,
    house_system: System,
    #[serde(default)]
    include_placements: bool,
}

fn quarter_label(q: u8) -> Result<Value, Code> {
    let n = Nakshatra::from_quarter(q).ok_or("calculation_error")?;
    Ok(json!({"number":n.number(),"pada":n.pada(),"d1_sign":n.rashi(),"d9_sign":n.navamsha()}))
}

impl BirthChanges {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (name, system) = self.house_system.resolve();
        let rows = kernel
            .birth_changes(
                self.start_tt_seconds,
                self.end_tt_seconds,
                self.longitude,
                self.latitude,
                system,
            )
            .map_err(error)?;
        let changes: Vec<_> = rows
            .into_iter()
            .map(|c| {
                let kind = match c.kind {
                    ChangeKind::TropicalSign => "tropical_sign",
                    ChangeKind::LahiriPada => "lahiri_pada",
                    ChangeKind::House => "house",
                };
                let mut row = json!({"tt_seconds":c.tt_seconds, "naif":c.body.map(|b| b as i32), "kind":kind,
                "before":c.before,"after":c.after,"grazing":c.grazing});
                if self.include_placements && c.kind == ChangeKind::LahiriPada {
                    row["before_placement"] = quarter_label(c.before)?;
                    row["after_placement"] = quarter_label(c.after)?;
                }
                Ok(row)
            })
            .collect::<Result<_, Code>>()?;
        Ok(json!({"ephemeris":"de440s","house_system":name,"changes":changes}))
    }
}

impl Western {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let (name, system) = self.house_system.resolve();
        let chart = western::Chart::new(epoch, kernel, self.longitude, self.latitude, system)
            .map_err(error)?;
        result["ephemeris"] = json!("de440s");
        result["tropical"] = angles(chart.axes);
        result["house_system"] = json!(name);
        result["cusps_deg"] = json!(chart.houses.cusps());
        let moon = chart.placement(Body::Moon).ok_or("calculation_error")?;
        result["nakshatra"] = nakshatra(moon.planet.position)?;
        if let Some(orb) = self.aspect_orb_deg {
            let hits = chart.aspects(orb).map_err(error)?;
            result["aspect_orb_deg"] = json!(orb);
            result["aspects"] = Value::Array(hits.into_iter().map(aspect).collect());
        }
        let mut rows = Vec::with_capacity(chart.bodies().len());
        for p in chart.bodies() {
            let mut row = planet(p.planet);
            row["sign"] = json!(p.sign);
            row["house"] = json!(p.house);
            rows.push(row);
        }
        result["bodies"] = Value::Array(rows);
        Ok(result)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct VargaInput {
    division: u8,
    longitude_deg: f64,
    ascendant_deg: f64,
}

impl VargaInput {
    pub(super) fn calculate(self) -> Result<Value, Code> {
        let d = indian::Division::new(self.division).ok_or("invalid_division")?;
        varga(d, self.longitude_deg, self.ascendant_deg)
    }
}

fn varga(d: indian::Division, lon: f64, asc: f64) -> Result<Value, Code> {
    let v = d.placement(lon, asc).ok_or("invalid_longitude")?;
    Ok(json!({"division":d.factor(), "part":v.part, "sign":v.sign, "house":v.house}))
}

fn place(
    row: &mut Value,
    p: indian::Placement,
    lon: f64,
    asc: f64,
    divisions: &[indian::Division],
) -> Result<(), Code> {
    row["nakshatra"] = mansion(p.nakshatra);
    row["d1_sign"] = json!(p.d1_sign);
    row["d1_house"] = json!(p.d1_house);
    row["d9_sign"] = json!(p.d9_sign);
    row["d9_house"] = json!(p.d9_house);
    if !divisions.is_empty() {
        let rows = divisions
            .iter()
            .map(|&d| varga(d, lon, asc))
            .collect::<Result<_, _>>()?;
        row["divisions"] = Value::Array(rows);
    }
    Ok(())
}

fn yoga(row: indian::YogaMatch) -> Value {
    use indian::Yoga::*;
    let name = match row.yoga {
        Ruchaka => "ruchaka",
        Bhadra => "bhadra",
        Hamsa => "hamsa",
        Malavya => "malavya",
        Shasha => "shasha",
        Sunapha => "sunapha",
        Anapha => "anapha",
        Durudhara => "durudhara",
        Vesi => "vesi",
        Vosi => "vosi",
        Ubhayachari => "ubhayachari",
    };
    let bodies: Vec<_> = row.bodies.into_iter().map(|p| p as i32).collect();
    json!({"yoga":name,"naifs":bodies})
}

impl Indian {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let model = match self.node_model {
            Nodes::Mean => NodeModel::Mean,
            Nodes::True => NodeModel::True,
        };
        let mut divisions = Vec::new();
        for factor in self.divisions {
            let d = indian::Division::new(factor).ok_or("invalid_division")?;
            if divisions.contains(&d) {
                return Err("invalid_division");
            }
            divisions.push(d);
        }
        let chart = indian::Chart::new(epoch, kernel, self.longitude, self.latitude, model)
            .map_err(error)?;
        result["ephemeris"] = json!("de440s");
        result["lahiri"] = angles(chart.axes);
        if self.yogas {
            result["yogas"] = Value::Array(chart.yogas().into_iter().map(yoga).collect());
        }
        let asc = chart.axes.ascendant;
        place(
            &mut result["ascendant"],
            chart.ascendant,
            asc,
            asc,
            &divisions,
        )?;
        let mut rows = Vec::with_capacity(chart.bodies().len());
        for p in chart.bodies() {
            let mut row = planet(p.planet);
            place(
                &mut row,
                p.placement,
                p.planet.position.lahiri_deg,
                asc,
                &divisions,
            )?;
            if self.vimsopaka {
                let score = chart.vimsopaka(p.planet.body).ok_or("calculation_error")?;
                let terms: Vec<_> = score
                    .divisions
                    .iter()
                    .map(|term| {
                        json!({
                            "division":term.division.factor(),"sign":term.sign,
                            "lord_naif":term.lord as i32,"points":term.points
                        })
                    })
                    .collect();
                row["vimsopaka"] = json!({
                    "shadvarga":score.shadvarga, "saptavarga":score.saptavarga,
                    "dashavarga":score.dashavarga,"shodashavarga":score.shodashavarga,
                    "divisions":terms
                });
            }
            if self.graha_drishti {
                row["graha_drishti"] = Value::Array(
                    chart
                        .graha_drishti(p.planet.body)
                        .map(|d| json!({"count":d.count, "sign":d.sign, "house":d.house}))
                        .collect(),
                );
            }
            rows.push(row);
        }
        result["bodies"] = Value::Array(rows);
        result["node_model"] = json!(node_name(model));
        for (key, pos, placement) in [
            ("rahu", chart.nodes.ascending, chart.rahu),
            ("ketu", chart.nodes.descending, chart.ketu),
        ] {
            let mut row = position(pos);
            node_rates(&mut row, chart.nodes);
            place(&mut row, placement, pos.lahiri_deg, asc, &divisions)?;
            result[key] = row;
        }
        Ok(result)
    }
}
