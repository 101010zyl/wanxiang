use super::*;
use wanxiang::astro::{AspectPhase, ChangeKind, HouseSystem, major_aspect, zodiac_sign};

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
enum System {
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
    node_model: NodeModel,
    #[serde(default)]
    graha_drishti: bool,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum NodeModel {
    Mean,
    True,
}

fn orb<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    f64::deserialize(d).map(Some)
}

fn aspects(planets: &[Planet], orb: f64) -> Result<Value, Code> {
    let mut hits = Vec::new();
    for (i, a) in planets.iter().enumerate() {
        for b in &planets[i + 1..] {
            let Some(hit) = major_aspect(
                a.position.tropical_deg,
                a.tropical_deg_per_day,
                b.position.tropical_deg,
                b.tropical_deg_per_day,
                orb,
            )
            .map_err(error)?
            else {
                continue;
            };
            let phase = match hit.phase {
                AspectPhase::Exact => "exact",
                AspectPhase::Applying => "applying",
                AspectPhase::Separating => "separating",
                AspectPhase::Unresolved => "unresolved",
            };
            hits.push(json!({"a_naif":a.body as i32, "b_naif":b.body as i32,
                "angle_deg":hit.angle_deg,"orb_deg":hit.orb_deg,"phase":phase}));
        }
    }
    Ok(Value::Array(hits))
}

impl System {
    fn resolve(self) -> (&'static str, HouseSystem) {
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
                json!({"tt_seconds":c.tt_seconds, "naif":c.body.map(|b| b as i32), "kind":kind,
                "before":c.before,"after":c.after,"grazing":c.grazing})
            })
            .collect();
        Ok(json!({"ephemeris":"de440s","house_system":name,"changes":changes}))
    }
}

impl Western {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let axes = epoch.axes(self.longitude, self.latitude).map_err(error)?;
        let (name, system) = self.house_system.resolve();
        let houses = epoch
            .houses(self.longitude, self.latitude, system)
            .map_err(error)?;
        let planets = epoch.planets(kernel).map_err(error)?;
        result["ephemeris"] = json!("de440s");
        result["tropical"] = angles(axes);
        result["house_system"] = json!(name);
        result["cusps_deg"] = json!(houses.cusps());
        result["nakshatra"] = nakshatra(planets[1].position)?;
        if let Some(orb) = self.aspect_orb_deg {
            result["aspect_orb_deg"] = json!(orb);
            result["aspects"] = aspects(&planets, orb)?;
        }
        let mut rows = Vec::with_capacity(planets.len());
        for p in planets {
            let deg = p.position.tropical_deg;
            let mut row = planet(p);
            row["sign"] = json!(zodiac_sign(deg).ok_or("calculation_error")?);
            row["house"] = json!(houses.house_of(deg).ok_or("calculation_error")?);
            rows.push(row);
        }
        result["bodies"] = Value::Array(rows);
        Ok(result)
    }
}

fn place(row: &mut Value, degrees: f64, asc: Nakshatra) -> Result<Nakshatra, Code> {
    let n = Nakshatra::from_sidereal(degrees).ok_or("calculation_error")?;
    row["nakshatra"] = mansion(n);
    row["d1_sign"] = json!(n.rashi());
    row["d1_house"] = json!(n.rashi_house(asc));
    row["d9_sign"] = json!(n.navamsha());
    row["d9_house"] = json!(n.navamsha_house(asc));
    Ok(n)
}

impl Indian {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let axes = epoch
            .lahiri_axes(self.longitude, self.latitude)
            .map_err(error)?;
        let asc = Nakshatra::from_sidereal(axes.ascendant).ok_or("calculation_error")?;
        result["ephemeris"] = json!("de440s");
        result["lahiri"] = angles(axes);
        place(&mut result["ascendant"], axes.ascendant, asc)?;
        let planets = epoch.planets(kernel).map_err(error)?;
        let mut rows = Vec::with_capacity(7);
        for p in &planets[..7] {
            let mut row = planet(*p);
            let n = place(&mut row, p.position.lahiri_deg, asc)?;
            if self.graha_drishti {
                row["graha_drishti"] = Value::Array(
                    p.body
                        .graha_drishti(n, asc)
                        .map(|d| json!({"count":d.count, "sign":d.sign, "house":d.house}))
                        .collect(),
                );
            }
            rows.push(row);
        }
        result["bodies"] = Value::Array(rows);
        let source = match self.node_model {
            NodeModel::Mean => None,
            NodeModel::True => Some(kernel),
        };
        let (model, pair) = lunar_pair(epoch, source)?;
        result["node_model"] = json!(model);
        for (key, pos) in [("rahu", pair.ascending), ("ketu", pair.descending)] {
            let mut row = position(pos);
            node_rates(&mut row, pair);
            place(&mut row, pos.lahiri_deg, asc)?;
            result[key] = row;
        }
        Ok(result)
    }
}
