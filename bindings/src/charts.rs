use super::*;
use placements::System;
use wanxiang::western::{Chart, CompositeHouses, HouseSystem};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Site {
    #[serde(deserialize_with = "object")]
    birth: SkyInput,
    longitude: f64,
    latitude: f64,
}

impl Site {
    pub(super) fn shadbala(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let chart = epoch
            .shadbala(kernel, self.longitude, self.latitude)
            .map_err(error)?;
        let c = chart.clock;
        result["ephemeris"] = json!("de440s");
        result["birth_tt_seconds"] = json!(epoch.tt_seconds());
        result["lahiri"] = angles(chart.axes);
        result["clock"] = json!({
            "sunrise_date":c.sunrise_date.to_string(),
            "sunrise_tt_seconds":c.sunrise_tt_seconds, "sunset_tt_seconds":c.sunset_tt_seconds,
            "next_sunrise_tt_seconds":c.next_sunrise_tt_seconds,"apparent_hour":c.apparent_hour
        });
        result["bodies"] = json!(chart.bodies.map(|p| {
            let s = p.sthana;
            let k = p.kala;
            json!({
                "naif":p.body as i32,"lahiri_deg":p.lahiri_deg,"declination_deg":p.declination_deg,
                "benefic":p.benefic,
                "sthana":{"uchcha":s.uchcha,"saptavargaja":s.saptavargaja,"ojayugma":s.ojayugma,
                    "kendradi":s.kendradi,"drekkana":s.drekkana,"total":s.total()},
                "dig":p.dig,
                "kala":{"nathonnata":k.nathonnata,"paksha":k.paksha,"tribhaga":k.tribhaga,
                    "abda":k.abda,"masa":k.masa,"vara":k.vara,"hora":k.hora,
                    "ayana":k.ayana,"yuddha":k.yuddha,"total":k.total()},
                "chesta":p.chesta,"naisargika":p.naisargika,"drik":p.drik,
                "total_virupas":p.total_virupas(),"rupas":p.rupas(),
                "required_virupas":p.required_virupas,"ratio":p.ratio()
            })
        }));
        Ok(result)
    }

    fn natal(self, kernel: &De440s<'_>, system: HouseSystem) -> Result<(Chart, Value), Code> {
        let (_, epoch, mut result) = sky_clock(self.birth)?;
        let chart =
            Chart::new(epoch, kernel, self.longitude, self.latitude, system).map_err(error)?;
        result["longitude"] = json!(self.longitude);
        result["latitude"] = json!(self.latitude);
        result["tropical"] = angles(chart.axes);
        result["cusps_deg"] = json!(chart.houses.cusps());
        result["bodies"] = Value::Array(
            chart
                .bodies()
                .iter()
                .map(|p| {
                    placement(
                        p.planet.body,
                        p.planet.position.tropical_deg,
                        p.sign,
                        p.house,
                    )
                })
                .collect(),
        );
        Ok((chart, result))
    }
}

fn placement(body: Body, longitude: f64, sign: u8, house: u8) -> Value {
    json!({"naif":body as i32,"tropical_deg":longitude,"sign":sign,"house":house})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pair {
    #[serde(deserialize_with = "object")]
    a: Site,
    #[serde(deserialize_with = "object")]
    b: Site,
    house_system: System,
    aspect_orb_deg: f64,
}

impl Pair {
    pub(super) fn calculate(
        self,
        kernel: Option<&De440s<'_>>,
        composite: bool,
    ) -> Result<Value, Code> {
        let (name, system) = self.house_system.resolve();
        let houses = match (composite, system) {
            (false, _) => None,
            (true, HouseSystem::Equal) => Some(CompositeHouses::Equal),
            (true, HouseSystem::WholeSign) => Some(CompositeHouses::WholeSign),
            (true, HouseSystem::Placidus) => return Err("invalid_request"),
        };
        let kernel = kernel.ok_or("ephemeris_required")?;
        let orb = self.aspect_orb_deg;
        let (a, first) = self.a.natal(kernel, system)?;
        let (b, second) = self.b.natal(kernel, system)?;
        let mut result = json!({"ephemeris":"de440s","a":first,"b":second,"house_system":name,"aspect_orb_deg":orb});
        let aspects = if let Some(houses) = houses {
            let chart = a.midpoint_composite(&b, houses, orb).map_err(error)?;
            result["tropical"] = angles(chart.axes);
            result["cusps_deg"] = json!(chart.houses.cusps());
            result["bodies"] = Value::Array(
                chart
                    .bodies
                    .into_iter()
                    .map(|p| placement(p.body, p.tropical_deg, p.sign, p.house))
                    .collect(),
            );
            chart.aspects
        } else {
            let synastry = a.synastry(&b, orb).map_err(error)?;
            result["overlays"] = Value::Array(
                synastry
                    .overlays
                    .into_iter()
                    .map(|p| json!({"naif":p.body as i32,"a_in_b":p.a_in_b,"b_in_a":p.b_in_a}))
                    .collect(),
            );
            synastry.aspects
        };
        result["aspects"]=Value::Array(aspects.into_iter().map(|p|
            json!({"a_naif":p.a as i32,"b_naif":p.b as i32,"angle_deg":p.angle_deg,"orb_deg":p.orb_deg})
        ).collect());
        Ok(result)
    }
}
