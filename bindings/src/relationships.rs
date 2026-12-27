use super::*;
use charts::Site;
use placements::System;
use wanxiang::western::{Chart, Composite, CompositePoint, DavisonMethod, Placement};

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum Method {
    Uncorrected,
    Spherical,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Davison {
    #[serde(deserialize_with = "object")]
    a: Site,
    #[serde(deserialize_with = "object")]
    b: Site,
    house_system: System,
    method: Method,
    aspect_orb_deg: f64,
}

fn bodies(rows: &[Placement]) -> Value {
    Value::Array(rows.iter().map(|p|json!({
        "naif":p.planet.body as i32,"tropical_deg":p.planet.position.tropical_deg,
        "tropical_deg_per_day":p.planet.tropical_deg_per_day,"sign":p.sign,"house":p.house
    })).collect())
}

impl Davison {
    pub(super) fn calculate(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (name, system) = self.house_system.resolve();
        let (key, method) = match self.method {
            Method::Uncorrected => ("uncorrected", DavisonMethod::Uncorrected),
            Method::Spherical => ("spherical", DavisonMethod::Spherical),
        };
        let (a, _) = self.a.western()?;
        let (b, _) = self.b.western()?;
        let d = a.davison(b, kernel, method, system).map_err(error)?;
        let aspects: Vec<_> = d
            .chart
            .aspects(self.aspect_orb_deg)
            .map_err(error)?
            .into_iter()
            .map(placements::aspect)
            .collect();
        Ok(json!({
            "ephemeris":"de440s","a_tt_seconds":a.epoch.tt_seconds(),"b_tt_seconds":b.epoch.tt_seconds(),
            "tt_seconds":d.tt_seconds,"method":key,"longitude":d.longitude,"latitude":d.latitude,
            "house_system":name,"aspect_orb_deg":self.aspect_orb_deg,"tropical":angles(d.chart.axes),
            "cusps_deg":d.chart.houses.cusps(),"bodies":bodies(d.chart.bodies()),"aspects":aspects
        }))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CompositeTransits {
    #[serde(deserialize_with = "object")]
    a: Site,
    #[serde(deserialize_with = "object")]
    b: Site,
    house_system: System,
    naif: i32,
    start_tt_seconds: f64,
    end_tt_seconds: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CompositeTransitChart {
    #[serde(deserialize_with = "object")]
    a: Site,
    #[serde(deserialize_with = "object")]
    b: Site,
    house_system: System,
    target_tt_seconds: f64,
    aspect_orb_deg: f64,
}

fn composite<'a, 'k>(
    a: Site,
    b: Site,
    system: System,
    kernel: Option<&'a De440s<'k>>,
) -> Result<(Composite, &'static str, &'a De440s<'k>), Code> {
    let (name, system) = system.resolve();
    let houses = charts::composite_houses(system)?;
    let kernel = kernel.ok_or("ephemeris_required")?;
    let natal = |site: Site| {
        let (s, _) = site.western()?;
        Chart::new(s.epoch, kernel, s.longitude, s.latitude, system).map_err(error)
    };
    let chart = natal(a)?
        .midpoint_composite(&natal(b)?, houses, 0.)
        .map_err(error)?;
    Ok((chart, name, kernel))
}

fn label(mut row: Value, point: CompositePoint) -> Value {
    let axis = match point {
        CompositePoint::Body(b) => {
            row["composite_naif"] = json!(b as i32);
            return row;
        }
        CompositePoint::Ascendant => "ascendant",
        CompositePoint::Descendant => "descendant",
        CompositePoint::Midheaven => "midheaven",
        CompositePoint::ImumCoeli => "imum_coeli",
    };
    row["axis"] = json!(axis);
    row
}

impl CompositeTransits {
    pub(super) fn calculate(self, kernel: Option<&De440s<'_>>) -> Result<Value, Code> {
        let (chart, name, kernel) = composite(self.a, self.b, self.house_system, kernel)?;
        let events = chart
            .transits(
                kernel,
                timeline::body(self.naif)?,
                self.start_tt_seconds,
                self.end_tt_seconds,
            )
            .map_err(error)?;
        let rows = events
            .into_iter()
            .map(|hit| {
                let mut row = timeline::row(hit.event);
                row["angle_deg"] = json!(hit.angle_deg);
                label(row, hit.point)
            })
            .collect();
        Ok(timeline::timeline(
            json!({"house_system":name}),
            self.naif,
            rows,
        ))
    }
}

impl CompositeTransitChart {
    pub(super) fn calculate(self, kernel: Option<&De440s<'_>>) -> Result<Value, Code> {
        let (chart, name, kernel) = composite(self.a, self.b, self.house_system, kernel)?;
        let target = self.target_tt_seconds;
        let orb = self.aspect_orb_deg;
        let moving = chart.transit_chart(kernel, target, orb).map_err(error)?;
        let aspects:Vec<_>=moving.aspects.into_iter().map(|hit|label(json!({
            "naif":hit.moving as i32,"angle_deg":hit.aspect.angle_deg,"orb_deg":hit.aspect.orb_deg,
            "phase":placements::phase(hit.aspect.phase)
        }),hit.point)).collect();
        Ok(
            json!({"ephemeris":"de440s","house_system":name,"target_tt_seconds":target,
            "aspect_orb_deg":orb,"bodies":bodies(&moving.bodies),"aspects":aspects}),
        )
    }
}
