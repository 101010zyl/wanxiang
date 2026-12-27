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
    pub(super) fn ashtakavarga(self, kernel: &De440s<'_>) -> Result<Value, Code> {
        let (epoch, mut result) = sky_epoch(self.birth)?;
        let chart = wanxiang::indian::Chart::new(
            epoch,
            kernel,
            self.longitude,
            self.latitude,
            NodeModel::Mean,
        )
        .map_err(error)?;
        let scores = chart.ashtakavarga();
        result["ephemeris"] = json!("de440s");
        result["birth_tt_seconds"] = json!(epoch.tt_seconds());
        result["lahiri"] = angles(chart.axes);
        result["sarva"] = json!(scores.sarva);
        result["bodies"]=json!(scores.bodies.map(|p|json!({
            "naif":p.body as i32,"prastara":p.prastara,"bindus":p.bindus,
            "trikona":p.trikona,"ekadhipatya":p.ekadhipatya,
            "rashi_pinda":p.rashi_pinda,"graha_pinda":p.graha_pinda,"shodhya_pinda":p.shodhya_pinda()
        })));
        Ok(result)
    }

    pub(super) fn shadbala(self, kernel: &De440s<'_>, houses: bool) -> Result<Value, Code> {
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
        if houses {
            let rows = chart.bhava_bala().ok_or("undefined_houses")?;
            result["houses"]=json!(rows.map(|h|json!({
                "house":h.house,"madhya_deg":h.madhya_deg,"sign":h.sign,"lord_naif":h.lord as i32,
                "adhipati":h.adhipati,"dig":h.dig,"drik":h.drik,"total_virupas":h.total_virupas(),"rupas":h.rupas()
            })));
            return Ok(result);
        }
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

    pub(super) fn western(self) -> Result<(wanxiang::western::Birth, Value), Code> {
        let (epoch, metadata) = sky_epoch(self.birth)?;
        Ok((
            wanxiang::western::Birth {
                epoch,
                longitude: self.longitude,
                latitude: self.latitude,
            },
            metadata,
        ))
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
        let houses = if composite {
            Some(composite_houses(system)?)
        } else {
            None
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
            result["overlays"] = overlays(synastry.overlays);
            synastry.aspects
        };
        result["aspects"]=Value::Array(aspects.into_iter().map(|p|
            json!({"a_naif":p.a as i32,"b_naif":p.b as i32,"angle_deg":p.angle_deg,"orb_deg":p.orb_deg})
        ).collect());
        Ok(result)
    }
}

pub(super) fn overlays(rows: Vec<wanxiang::western::Overlay>) -> Value {
    Value::Array(
        rows.into_iter()
            .map(|p| json!({"naif":p.body as i32,"a_in_b":p.a_in_b,"b_in_a":p.b_in_a}))
            .collect(),
    )
}

pub(super) fn composite_houses(system: HouseSystem) -> Result<CompositeHouses, Code> {
    match system {
        HouseSystem::Equal => Ok(CompositeHouses::Equal),
        HouseSystem::WholeSign => Ok(CompositeHouses::WholeSign),
        HouseSystem::Placidus => Err("invalid_request"),
    }
}
