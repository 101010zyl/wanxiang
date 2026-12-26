use super::*;
use wanxiang::astro::{Houses, zodiac_sign};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Western {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    longitude: f64,
    latitude: f64,
    house_system: System,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum System {
    WholeSign,
    Equal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Indian {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    longitude: f64,
    latitude: f64,
    node_model: NodeModel,
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum NodeModel {
    Mean,
    True,
}

impl Western {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let axes = epoch.axes(self.longitude, self.latitude).map_err(error)?;
        let (name, houses) = match self.house_system {
            System::WholeSign => ("whole_sign", Houses::whole_sign(axes.ascendant)),
            System::Equal => ("equal", Houses::equal(axes.ascendant)),
        };
        let houses = houses.ok_or("calculation_error")?;
        let planets = epoch.planets(kernel).map_err(error)?;
        result["ephemeris"] = json!("de440s");
        result["tropical"] = angles(axes);
        result["house_system"] = json!(name);
        result["cusps_deg"] = json!(houses.cusps());
        result["nakshatra"] = nakshatra(planets[1].position)?;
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

fn place(row: &mut Value, degrees: f64, asc: Nakshatra) -> Result<(), Code> {
    let n = Nakshatra::from_sidereal(degrees).ok_or("calculation_error")?;
    row["nakshatra"] = mansion(n);
    row["d1_sign"] = json!(n.rashi());
    row["d1_house"] = json!(n.rashi_house(asc));
    row["d9_sign"] = json!(n.navamsha());
    row["d9_house"] = json!(n.navamsha_house(asc));
    Ok(())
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
            place(&mut row, p.position.lahiri_deg, asc)?;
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
