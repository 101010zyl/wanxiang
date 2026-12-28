//! Optional, offline adapter shared by Python and JavaScript.
mod charts;
mod details;
mod observer;
mod placements;
mod relationships;
mod timeline;
use serde::Deserialize;
use serde_json::{Value, json};
use wanxiang::{
    Branch, Clock, DateTime, DayBoundary, Element, Error, FixedOffset, Longitude, NaiveDate,
    NaiveDateTime,
    astro::{
        Axes, Body, De440s, Epoch, Motion, Planet, Position, StateCenter, StateTarget,
        TimeEstimate, TimeModel, estimate_time,
    },
    clock_time, four_pillars_with_clock,
    indian::{Nakshatra, NodeModel},
    luck::{Cycle, Direction, Sex},
    lunisolar::{CalendarError, LunarDate, MonthKind},
    resolve_local,
    ziwei::{self, HorseRule, LeapMonth, Palace, Star, TransformationTable},
};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Request {
    Chart(#[serde(deserialize_with = "object")] Chart),
    Axes(#[serde(deserialize_with = "object")] AxisInput),
    EstimatedAxes(#[serde(deserialize_with = "object")] SiteInput),
    ToTt(#[serde(deserialize_with = "object")] SkyInput),
    FromTt(#[serde(deserialize_with = "object")] EventTime),
    Luminaries(#[serde(deserialize_with = "object")] SkyInput),
    LocalEvents(#[serde(deserialize_with = "object")] observer::Events),
    Observe(#[serde(deserialize_with = "object")] observer::Input),
    GeometricState(#[serde(deserialize_with = "object")] StateInput),
    Planets(#[serde(deserialize_with = "object")] SkyInput),
    MeanNodes(#[serde(deserialize_with = "object")] SkyInput),
    TrueNodes(#[serde(deserialize_with = "object")] SkyInput),
    BirthChanges(#[serde(deserialize_with = "object")] placements::BirthChanges),
    Ashtakavarga(#[serde(deserialize_with = "object")] charts::Site),
    BhavaBala(#[serde(deserialize_with = "object")] charts::Site),
    Shadbala(#[serde(deserialize_with = "object")] charts::Site),
    WesternDavison(#[serde(deserialize_with = "object")] relationships::Davison),
    CompositeTransits(#[serde(deserialize_with = "object")] relationships::CompositeTransits),
    CompositeTransitChart(
        #[serde(deserialize_with = "object")] relationships::CompositeTransitChart,
    ),
    ProgressedSynastry(#[serde(deserialize_with = "object")] timeline::ProgressedSynastry),
    WesternSynastry(#[serde(deserialize_with = "object")] charts::Pair),
    WesternComposite(#[serde(deserialize_with = "object")] charts::Pair),
    WesternNatal(#[serde(deserialize_with = "object")] placements::Western),
    Varga(#[serde(deserialize_with = "object")] placements::VargaInput),
    IndianNatal(#[serde(deserialize_with = "object")] placements::Indian),
    Vimshottari(#[serde(deserialize_with = "object")] timeline::Vimshottari),
    TropicalEvents(#[serde(deserialize_with = "object")] timeline::Events),
    LahiriEvents(#[serde(deserialize_with = "object")] timeline::Events),
    WesternProgressions(#[serde(deserialize_with = "object")] timeline::Progressions),
    ProgressionEvents(#[serde(deserialize_with = "object")] timeline::ProgressionEvents),
    WesternTransits(#[serde(deserialize_with = "object")] timeline::Transits),
    IndianTransits(#[serde(deserialize_with = "object")] timeline::Transits),
    IndianEvents(#[serde(deserialize_with = "object")] timeline::Transits),
    SolarReturns(#[serde(deserialize_with = "object")] timeline::Returns),
    #[serde(rename = "ziwei")]
    ZiWei(#[serde(deserialize_with = "object")] ZiWei),
    ToLunar(String),
    ToGregorian(#[serde(deserialize_with = "object")] Lunar),
    Terms(i32),
}

// Serde also accepts positional arrays for structs. A birth record must
// name its fields so declaration order never becomes part of the API.
fn object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
    use std::{fmt, marker::PhantomData};
    struct Object<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, fields: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(fields))
        }
    }
    d.deserialize_map(Object(PhantomData))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lunar {
    year: i32,
    month: u8,
    leap: bool,
    day: u8,
}

impl Lunar {
    fn into_date(self) -> Result<LunarDate, Code> {
        let kind = if self.leap {
            MonthKind::Leap
        } else {
            MonthKind::Regular
        };
        LunarDate::new(self.year, self.month, kind, self.day).map_err(calendar_error)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ZiWei {
    #[serde(deserialize_with = "object")]
    date: Lunar,
    hour: i32,
    leap_month: String,
    #[serde(default, deserialize_with = "some_string")]
    transformations: Option<String>,
    #[serde(default, deserialize_with = "some_object")]
    auxiliary: Option<AuxiliaryOptions>,
    #[serde(default, deserialize_with = "some_string")]
    limits: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuxiliaryOptions {
    horse: String,
}

// Omission is allowed. An explicit null does not name a source.
fn some_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteInput {
    local: String,
    zone: Zone,
    longitude: f64,
    latitude: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SkyInput {
    local: String,
    zone: Zone,
    #[serde(default, deserialize_with = "some_object")]
    corrections: Option<Corrections>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventTime {
    tt_seconds: f64,
    zone: Zone,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Corrections {
    ut1_minus_clock_seconds: f64,
    delta_t_seconds: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AxisInput {
    local: String,
    zone: Zone,
    longitude: f64,
    latitude: f64,
    ut1_minus_clock_seconds: f64,
    delta_t_seconds: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chart {
    local: String,
    zone: Zone,
    clock: Reading,
    boundary: Boundary,
    luck: Option<Luck>,
    #[serde(default, deserialize_with = "some_object")]
    details: Option<details::Options>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Zone {
    Iana(String),
    OffsetSeconds(i32),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Reading {
    Civil,
    Mean(f64),
    Apparent(f64),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Boundary {
    Midnight,
    ZiStart,
    Split,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Luck {
    Male,
    Female,
    Forward,
    Reverse,
}

type Code = &'static str;
type Birth = DateTime<FixedOffset>;

fn error(e: Error) -> Code {
    match e {
        Error::OutOfRange => "out_of_range",
        Error::InvalidLongitude => "invalid_longitude",
        Error::UnsupportedLatitude => "unsupported_latitude",
        Error::InvalidLatitude => "invalid_latitude",
        Error::InvalidHeight => "invalid_height",
        Error::InvalidPolarMotion => "invalid_polar_motion",
        Error::InvalidDut1 => "invalid_dut1",
        Error::OutsideEop => "outside_eop",
        Error::InvalidTimeCorrection => "invalid_time_correction",
        Error::UndefinedMidpoint => "undefined_midpoint",
        Error::UndefinedSolarDay => "undefined_solar_day",
        Error::UndefinedAxes => "undefined_axes",
        Error::UndefinedHouses => "undefined_houses",
        Error::InvalidAspect => "invalid_aspect",
        Error::InvalidEventSearch => "invalid_event_search",
        Error::InvalidEphemeris => "invalid_ephemeris",
        Error::OutsideEphemeris => "outside_ephemeris",
        Error::LeapSecond => "leap_second",
        Error::ClockGap => "clock_gap",
        Error::UnknownZone => "unknown_zone",
        Error::NonexistentTime => "nonexistent_time",
        Error::AmbiguousTime => "ambiguous_time",
        _ => "calculation_error",
    }
}

fn calendar_error(e: CalendarError) -> Code {
    match e {
        CalendarError::OutOfRange => "out_of_range",
        CalendarError::IncompleteYear => "incomplete_year",
        CalendarError::InvalidMonth => "invalid_month",
        CalendarError::NoLeapMonth => "no_leap_month",
        CalendarError::InvalidDay => "invalid_day",
        _ => "calendar_error",
    }
}

// Chrono accepts more than nine fractional digits and drops the excess.
// Reject those before choosing a side of a one-nanosecond boundary.
fn local_time(input: &str) -> Result<NaiveDateTime, Code> {
    let (whole, fraction) = input.split_once('.').unwrap_or((input, "0"));
    if whole.len() != 19
        || whole.as_bytes()[10] != b'T'
        || !matches!(fraction.len(), 1..=9)
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("invalid_time");
    }
    let t: NaiveDateTime = input.parse().map_err(|_| "invalid_time")?;
    if t.format("%Y-%m-%dT%H:%M:%S").to_string() != whole {
        return Err("invalid_time");
    }
    Ok(t)
}

fn label(t: NaiveDateTime) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.f").to_string()
}

fn resolve(local: NaiveDateTime, zone: Zone) -> Result<Birth, Code> {
    match zone {
        Zone::Iana(name) => resolve_local(local, name.parse().map_err(error)?).map_err(error),
        Zone::OffsetSeconds(s) => local
            .and_local_timezone(FixedOffset::east_opt(s).ok_or("invalid_offset")?)
            .single()
            .ok_or("invalid_time"),
    }
}

fn direction_key(direction: Direction) -> &'static str {
    match direction {
        Direction::Forward => "forward",
        Direction::Reverse => "reverse",
    }
}

fn periods(birth: Birth, direction: Direction) -> Result<Value, Code> {
    let cycle = Cycle::new(birth, direction).map_err(error)?;
    let age = cycle.start_age();
    let jie = cycle.jie();
    let periods: Vec<_> = (0..8)
        .map(|i| {
            let p = cycle.period(i);
            json!({"pillar":p.pillar.to_string(), "local":label(p.start.naive_local())})
        })
        .collect();
    Ok(json!({
        "direction":direction_key(direction),
        "jie":{"longitude":jie.longitude, "unix_seconds":jie.unix_seconds},
        "age":{"years":age.years, "months":age.months, "days":age.days,
               "subday_ns":age.subday.num_nanoseconds()},
        "periods":periods
    }))
}

fn some_object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    object(d).map(Some)
}

fn axes(input: AxisInput) -> Result<Value, Code> {
    let birth = resolve(local_time(&input.local)?, input.zone)?;
    let epoch =
        Epoch::new(birth, input.ut1_minus_clock_seconds, input.delta_t_seconds).map_err(error)?;
    axis_result(birth, epoch, input.longitude, input.latitude)
}

fn estimated_axes(input: SiteInput) -> Result<Value, Code> {
    let birth = resolve(local_time(&input.local)?, input.zone)?;
    let time = estimate_time(birth).map_err(error)?;
    let epoch =
        Epoch::new(birth, time.ut1_minus_clock_seconds, time.delta_t_seconds).map_err(error)?;
    let mut result = axis_result(birth, epoch, input.longitude, input.latitude)?;
    add_estimate(&mut result, time);
    Ok(result)
}

fn model_name(model: TimeModel) -> &'static str {
    match model {
        TimeModel::Historical => "historical",
        TimeModel::Estimated => "estimated",
        TimeModel::Projected => "projected",
    }
}

fn add_estimate(result: &mut Value, time: TimeEstimate) {
    result["time_model"] = json!(model_name(time.model));
    result["ut1_minus_clock_seconds"] = json!(time.ut1_minus_clock_seconds);
    result["delta_t_seconds"] = json!(time.delta_t_seconds);
}

fn instant_fields(birth: Birth) -> Value {
    json!({
        "unix_seconds":birth.timestamp(), "nanosecond":birth.timestamp_subsec_nanos(),
        "offset_seconds":birth.offset().local_minus_utc(),
    })
}

fn sky_clock(input: SkyInput) -> Result<(Birth, Epoch, Value), Code> {
    let birth = resolve(local_time(&input.local)?, input.zone)?;
    let mut result = instant_fields(birth);
    let epoch = if let Some(c) = input.corrections {
        result["time_model"] = json!("explicit");
        result["ut1_minus_clock_seconds"] = json!(c.ut1_minus_clock_seconds);
        result["delta_t_seconds"] = json!(c.delta_t_seconds);
        Epoch::new(birth, c.ut1_minus_clock_seconds, c.delta_t_seconds)
    } else {
        let time = estimate_time(birth).map_err(error)?;
        add_estimate(&mut result, time);
        Epoch::new(birth, time.ut1_minus_clock_seconds, time.delta_t_seconds)
    }
    .map_err(error)?;
    Ok((birth, epoch, result))
}

fn sky_epoch(input: SkyInput) -> Result<(Epoch, Value), Code> {
    let (_, epoch, mut result) = sky_clock(input)?;
    result["lahiri_deg"] = json!(epoch.lahiri_deg());
    Ok((epoch, result))
}

fn to_tt(input: SkyInput) -> Result<Value, Code> {
    let (birth, epoch, mut result) = sky_clock(input)?;
    result["local"] = json!(label(birth.naive_local()));
    result["tt_seconds"] = json!(epoch.tt_seconds());
    Ok(result)
}

fn from_tt(input: EventTime) -> Result<Value, Code> {
    let clock = wanxiang::astro::clock_from_tt(input.tt_seconds).map_err(error)?;
    let instant = match input.zone {
        Zone::Iana(name) => name
            .parse::<wanxiang::Tz>()
            .map_err(error)?
            .at(clock)
            .map_err(error)?,
        Zone::OffsetSeconds(s) => {
            clock.with_timezone(&FixedOffset::east_opt(s).ok_or("invalid_offset")?)
        }
    };
    let mut result = instant_fields(instant);
    add_estimate(&mut result, estimate_time(instant).map_err(error)?);
    result["local"] = json!(label(instant.naive_local()));
    result["tt_seconds"] = json!(input.tt_seconds);
    Ok(result)
}

fn nakshatra(p: Position) -> Result<Value, Code> {
    Nakshatra::from_sidereal(p.lahiri_deg)
        .map(mansion)
        .ok_or("calculation_error")
}

fn mansion(n: Nakshatra) -> Value {
    json!({"number":n.number(),"pada":n.pada(),"name":n.name()})
}

fn position(p: Position) -> Value {
    json!({
        "tropical_deg":p.tropical_deg, "lahiri_deg":p.lahiri_deg, "latitude_deg":p.latitude_deg
    })
}

fn motion(m: Motion) -> &'static str {
    match m {
        Motion::Direct => "direct",
        Motion::Retrograde => "retrograde",
        Motion::Unresolved => "unresolved",
    }
}

fn nodes(input: SkyInput, kernel: Option<&De440s<'_>>) -> Result<Value, Code> {
    let (epoch, mut result) = sky_epoch(input)?;
    let (model, pair) = match kernel {
        None => (NodeModel::Mean, epoch.mean_nodes()),
        Some(k) => (NodeModel::True, epoch.true_nodes(k).map_err(error)?),
    };
    result["node_model"] = json!(node_name(model));
    result["ascending"] = position(pair.ascending);
    result["descending"] = position(pair.descending);
    node_rates(&mut result, pair);
    Ok(result)
}

fn node_name(model: NodeModel) -> &'static str {
    match model {
        NodeModel::Mean => "mean_iers_2003",
        NodeModel::True => "osculating_de440s",
    }
}

fn node_rates(result: &mut Value, pair: wanxiang::astro::LunarNodes) {
    result["tropical_deg_per_day"] = json!(pair.tropical_deg_per_day);
    result["lahiri_deg_per_day"] = json!(pair.lahiri_deg_per_day);
    result["tropical_motion"] = json!(motion(pair.tropical_motion()));
    result["lahiri_motion"] = json!(motion(pair.lahiri_motion()));
}

fn luminaries(input: SkyInput, kernel: Option<&De440s<'_>>) -> Result<Value, Code> {
    let (epoch, mut result) = sky_epoch(input)?;
    let pair = epoch.luminaries(kernel).map_err(error)?;
    result["ephemeris"] = json!(if kernel.is_some() {
        "de440s"
    } else {
        "builtin"
    });
    result["sun"] = position(pair.sun);
    result["moon"] = position(pair.moon);
    result["nakshatra"] = nakshatra(pair.moon)?;
    Ok(result)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StateInput {
    naif: i32,
    center_naif: i32,
    tdb_seconds: f64,
}

fn geometric_state(input: StateInput, kernel: &De440s<'_>) -> Result<Value, Code> {
    let target = match input.naif {
        399 => StateTarget::Earth,
        id => StateTarget::Body(timeline::body(id).map_err(|_| "invalid_request")?),
    };
    let center = match input.center_naif {
        0 => StateCenter::SolarSystemBarycenter,
        10 => StateCenter::Sun,
        399 => StateCenter::Earth,
        _ => return Err("invalid_request"),
    };
    let state = kernel
        .geometric_state(target, center, input.tdb_seconds)
        .map_err(error)?;
    Ok(json!({
        "ephemeris":"de440s", "frame":"J2000", "tdb_seconds":input.tdb_seconds,
        "naif":input.naif, "center_naif":input.center_naif,
        "position_km":state.position_km, "velocity_km_s":state.velocity_km_s,
        "distance_km":state.distance_km()
    }))
}

fn planets(input: SkyInput, kernel: &De440s<'_>) -> Result<Value, Code> {
    let (epoch, mut result) = sky_epoch(input)?;
    let planets = epoch.planets(kernel).map_err(error)?;
    result["ephemeris"] = json!("de440s");
    let moon = planets
        .iter()
        .find(|p| p.body == Body::Moon)
        .ok_or("calculation_error")?;
    result["nakshatra"] = nakshatra(moon.position)?;
    result["bodies"] = Value::Array(planets.into_iter().map(planet).collect());
    Ok(result)
}

fn planet(p: Planet) -> Value {
    json!({
        "naif":p.body as i32, "tropical_deg":p.position.tropical_deg,
        "lahiri_deg":p.position.lahiri_deg, "latitude_deg":p.position.latitude_deg,
        "tropical_deg_per_day":p.tropical_deg_per_day, "lahiri_deg_per_day":p.lahiri_deg_per_day,
        "tropical_motion":motion(p.tropical_motion()), "lahiri_motion":motion(p.lahiri_motion()),
        "near_sun":p.near_sun
    })
}

fn angles(v: Axes) -> Value {
    json!({
        "ascendant":v.ascendant, "midheaven":v.midheaven,
        "descendant":v.descendant, "imum_coeli":v.imum_coeli
    })
}

fn axis_result(
    birth: DateTime<FixedOffset>,
    epoch: Epoch,
    lon: f64,
    lat: f64,
) -> Result<Value, Code> {
    Ok(json!({
        "unix_seconds":birth.timestamp(), "nanosecond":birth.timestamp_subsec_nanos(),
        "offset_seconds":birth.offset().local_minus_utc(),
        "gast_deg":epoch.gast_deg(), "obliquity_deg":epoch.obliquity_deg(),
        "tdb_seconds":epoch.tdb_seconds(), "lahiri_deg":epoch.lahiri_deg(),
        "tropical":angles(epoch.axes(lon, lat).map_err(error)?),
        "lahiri":angles(epoch.lahiri_axes(lon, lat).map_err(error)?)
    }))
}

fn chart(input: Chart) -> Result<Value, Code> {
    let birth = resolve(local_time(&input.local)?, input.zone)?;
    let clock = match input.clock {
        Reading::Civil => Clock::Civil,
        Reading::Mean(lon) => Clock::LocalMean(Longitude::from_degrees(lon).map_err(error)?),
        Reading::Apparent(lon) => {
            Clock::LocalApparent(Longitude::from_degrees(lon).map_err(error)?)
        }
    };
    let boundary = match input.boundary {
        Boundary::Midnight => DayBoundary::Midnight,
        Boundary::ZiStart => DayBoundary::ZiStart,
        Boundary::Split => DayBoundary::SplitZi,
    };
    let p = four_pillars_with_clock(birth, boundary, clock).map_err(error)?;
    let mut result = json!({
        "offset_seconds": birth.offset().local_minus_utc(),
        "unix_seconds": birth.timestamp(), "nanosecond": birth.timestamp_subsec_nanos(),
        "clock":label(clock_time(birth, clock).map_err(error)?),
        "pillars":([p.year, p.month, p.day, p.hour].map(|x| x.to_string()))
    });
    if let Some(options) = input.details {
        result["details"] = details::describe(p, options)?;
    }
    if let Some(choice) = input.luck {
        let direction = match choice {
            Luck::Male => Direction::from_year(p.year.stem(), Sex::Male),
            Luck::Female => Direction::from_year(p.year.stem(), Sex::Female),
            Luck::Forward => Direction::Forward,
            Luck::Reverse => Direction::Reverse,
        };
        result["luck"] = periods(birth, direction)?;
    }
    Ok(result)
}

fn element(value: Element) -> &'static str {
    match value {
        Element::Wood => "wood",
        Element::Fire => "fire",
        Element::Earth => "earth",
        Element::Metal => "metal",
        Element::Water => "water",
    }
}

fn star_key(star: Star) -> Result<&'static str, Code> {
    Ok(match star {
        Star::ZiWei => "zi_wei",
        Star::TianJi => "tian_ji",
        Star::TaiYang => "tai_yang",
        Star::WuQu => "wu_qu",
        Star::TianTong => "tian_tong",
        Star::LianZhen => "lian_zhen",
        Star::TianFu => "tian_fu",
        Star::TaiYin => "tai_yin",
        Star::TanLang => "tan_lang",
        Star::JuMen => "ju_men",
        Star::TianXiang => "tian_xiang",
        Star::TianLiang => "tian_liang",
        Star::QiSha => "qi_sha",
        Star::PoJun => "po_jun",
        Star::WenChang => "wen_chang",
        Star::WenQu => "wen_qu",
        Star::ZuoFu => "zuo_fu",
        Star::YouBi => "you_bi",
        _ => return Err("unsupported_star"),
    })
}

fn natal(input: ZiWei) -> Result<Value, Code> {
    let source = match input.transformations.as_deref() {
        None => None,
        Some("quan_shu") => Some(TransformationTable::QuanShu),
        Some("dou_shu_juan") => Some(TransformationTable::DouShuJuan),
        Some("yun_zhong_qing") => Some(TransformationTable::YunZhongQing),
        _ => return Err("invalid_request"),
    };
    let rule = match input.leap_month.as_str() {
        "following" => LeapMonth::Following,
        "repeat" => LeapMonth::Repeat,
        _ => return Err("invalid_request"),
    };
    let hour = Branch::from_index(input.hour).ok_or("invalid_hour")?;
    let c = ziwei::Chart::new(input.date.into_date()?, hour, rule);
    let limits = match input.limits.as_deref() {
        Some("male") => Some(c.limits(Sex::Male)),
        Some("female") => Some(c.limits(Sex::Female)),
        None => None,
        _ => return Err("invalid_request"),
    };
    let mut ages = json!({});
    let mut palaces = json!({});
    for palace in Palace::ALL {
        let key = match palace {
            Palace::Life => "life",
            Palace::Siblings => "siblings",
            Palace::Spouse => "spouse",
            Palace::Children => "children",
            Palace::Wealth => "wealth",
            Palace::Health => "health",
            Palace::Travel => "travel",
            Palace::Friends => "friends",
            Palace::Career => "career",
            Palace::Property => "property",
            Palace::Fortune => "fortune",
            Palace::Parents => "parents",
        };
        palaces[key] = json!(c.palace(palace).to_string());
        if let Some(schedule) = limits {
            let a = schedule.ages(palace);
            ages[key] = json!({"decade_start":a.decade_start, "decade_end":a.decade_end,
                               "minor_start":a.minor_start});
        }
    }
    let mut stars = json!({});
    for star in Star::ALL {
        let key = star_key(star)?;
        stars[key] = json!(c.position(star).index());
    }
    let bureau = c.bureau();
    let mut result = json!({"palaces":palaces, "body":c.body().to_string(),
              "bureau":{"element":element(bureau.element()), "number":bureau.number()}, "stars":stars});
    if let Some(schedule) = limits {
        result["limits"] = json!({
            "sex": input.limits, "ages": ages,
            "decade_direction":direction_key(schedule.decade_direction()),
            "minor_direction":direction_key(schedule.minor_direction())
        });
    }
    if let Some(table) = source {
        let roles = c.transformations(table);
        result["transformations"] = json!({
            "table":input.transformations, "lunar_year":c.lunar_year().to_string(),
            "lu":star_key(roles.lu)?, "quan":star_key(roles.quan)?,
            "ke":star_key(roles.ke)?, "ji":star_key(roles.ji)?,
        });
    }
    if let Some(options) = input.auxiliary {
        let rule = match options.horse.as_str() {
            "birth_year" => HorseRule::BirthYear,
            "counted_month" => HorseRule::CountedMonth,
            _ => return Err("invalid_request"),
        };
        let a = c.auxiliary(rule);
        result["auxiliary"] = json!({"horse":options.horse, "stars":{
            "lu_cun":a.lu_cun.index(), "qing_yang":a.qing_yang.index(), "tuo_luo":a.tuo_luo.index(),
            "tian_kui":a.tian_kui.index(), "tian_yue":a.tian_yue.index(),
            "di_kong":a.di_kong.index(), "di_jie":a.di_jie.index(),
            "huo_xing":a.huo_xing.index(), "ling_xing":a.ling_xing.index(), "tian_ma":a.tian_ma.index()
        }});
    }
    Ok(result)
}

fn run(input: &str, kernel: Option<&De440s<'_>>) -> Result<Value, Code> {
    let required = kernel.ok_or("ephemeris_required");
    match serde_json::from_str(input).map_err(|_| "invalid_request")? {
        Request::ToTt(input) => to_tt(input),
        Request::FromTt(input) => from_tt(input),
        Request::Luminaries(input) => luminaries(input, kernel),
        Request::MeanNodes(input) => nodes(input, None),
        Request::TrueNodes(input) => nodes(input, Some(required?)),
        Request::LocalEvents(input) => input.calculate(required?),
        Request::Observe(input) => input.calculate(required?),
        Request::GeometricState(input) => geometric_state(input, required?),
        Request::Planets(input) => planets(input, required?),
        Request::BirthChanges(input) => input.calculate(required?),
        Request::Ashtakavarga(input) => input.ashtakavarga(required?),
        Request::BhavaBala(input) => input.shadbala(required?, true),
        Request::Shadbala(input) => input.shadbala(required?, false),
        Request::WesternDavison(input) => input.calculate(required?),
        Request::CompositeTransits(input) => input.calculate(kernel),
        Request::CompositeTransitChart(input) => input.calculate(kernel),
        Request::ProgressedSynastry(input) => input.calculate(required?),
        Request::WesternSynastry(input) => input.calculate(kernel, false),
        Request::WesternComposite(input) => input.calculate(kernel, true),
        Request::WesternNatal(input) => input.calculate(required?),
        Request::IndianNatal(input) => input.calculate(required?),
        Request::Vimshottari(input) => input.calculate(required?),
        Request::TropicalEvents(input) => input.calculate(required?, false),
        Request::LahiriEvents(input) => input.calculate(required?, true),
        Request::WesternProgressions(input) => input.calculate(required?),
        Request::ProgressionEvents(input) => input.calculate(required?),
        Request::WesternTransits(input) => input.western(required?),
        Request::IndianTransits(input) => input.indian(required?, false),
        Request::IndianEvents(input) => input.indian(required?, true),
        Request::SolarReturns(input) => input.calculate(required?),
        _ if kernel.is_some() => Err("invalid_request"),
        Request::Varga(input) => input.calculate(),
        Request::Chart(input) => chart(input),
        Request::Axes(input) => axes(input),
        Request::EstimatedAxes(input) => estimated_axes(input),
        Request::ZiWei(input) => natal(input),
        Request::ToLunar(s) => {
            let date: NaiveDate = s.parse().map_err(|_| "invalid_date")?;
            if date.to_string() != s {
                return Err("invalid_date");
            }
            let lunar = LunarDate::from_gregorian(date).map_err(calendar_error)?;
            Ok(json!({"year":lunar.year(), "month":lunar.month(),
                      "leap":lunar.is_leap(), "day":lunar.day()}))
        }
        Request::ToGregorian(d) => Ok(json!(d.into_date()?.to_gregorian().to_string())),
        Request::Terms(year) => Ok(Value::Array(
            wanxiang::solar_terms(year)
                .map_err(error)?
                .map(|e| json!({"longitude":e.longitude, "unix_seconds":e.unix_seconds}))
                .collect(),
        )),
    }
}

/// Accept one JSON request and return either an ok value or an error code.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pyfunction)]
pub fn calculate(input: &str) -> String {
    reply(run(input, None))
}

/// A reusable, verified copy of the caller's DE440s kernel.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pyclass(frozen))]
pub struct Ephemeris(De440s<'static>);

/// Verify once. A wrong file returns None in Python.
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pyfunction)]
pub fn load_de440s(bytes: &[u8]) -> Option<Ephemeris> {
    Some(Ephemeris(De440s::new(bytes).ok()?.into_owned()))
}

/// Verify once. A wrong file returns undefined in JS.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = load_de440s)]
pub fn load_de440s_owned(bytes: Vec<u8>) -> Option<Ephemeris> {
    De440s::from_owned(bytes).ok().map(Ephemeris)
}

/// Verify the fixed 1900–2052 subset generated by tools/civil_subset.py.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = load_civil_subset)]
pub fn load_civil_subset_owned(bytes: Vec<u8>) -> Option<Ephemeris> {
    De440s::from_civil_subset(bytes).ok().map(Ephemeris)
}

/// Verify the fixed 1900–2052 subset generated by tools/civil_subset.py.
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pyfunction)]
pub fn load_civil_subset(bytes: &[u8]) -> Option<Ephemeris> {
    Some(Ephemeris(
        De440s::from_civil_subset(bytes).ok()?.into_owned(),
    ))
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pymethods)]
impl Ephemeris {
    /// Compute positions, nodes, natal placements or timelines. Reject unrelated requests.
    pub fn calculate(&self, input: &str) -> String {
        reply(run(input, Some(&self.0)))
    }
}

fn reply(result: Result<Value, Code>) -> String {
    match result {
        Ok(value) => json!({"ok":value}),
        Err(code) => json!({"error":code}),
    }
    .to_string()
}

#[cfg(not(target_arch = "wasm32"))]
#[pyo3::pymodule]
mod wanxiang_bindings {
    #[pymodule_export]
    use super::{Ephemeris, calculate, load_civil_subset, load_de440s};
}
