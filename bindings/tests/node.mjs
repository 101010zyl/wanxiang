import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { calculate, load_civil_subset, load_de440s } from "../target/web/wanxiang_bindings.js";

const path = new URL("../target/web/wanxiang_bindings_bg.wasm", import.meta.url);
await init({ module_or_path: await readFile(path) });
const ask = request => JSON.parse(calculate(JSON.stringify(request)));

const zone = {iana:"America/Chicago"};
const event = ask({from_tt:{tt_seconds:765281739.184, zone}}).ok;
assert.equal(event.local, "2024-04-01T17:14:30");
assert.equal(event.offset_seconds, -18000);
assert.deepEqual(ask({to_tt:{local:event.local, zone}}).ok, event);
assert.equal(ask({from_tt:{tt_seconds:536500868.5, zone}}).error, "leap_second");

const chart = {
  local: "2024-02-04T16:30:00",
  zone: { iana: "Asia/Shanghai" },
  clock: { apparent: 116.4 },
  boundary: "split",
  luck: "reverse",
};
const { ok } = ask({ chart });
assert.deepEqual(ok.pillars, ["甲辰", "丙寅", "戊戌", "庚申"]);
assert.equal(ok.luck.periods.length, 8);
assert.equal(ok.luck.jie.unix_seconds, ask({ terms: 2024 }).ok[2].unix_seconds);
const lunar = { year: 2033, month: 11, leap: true, day: 1 };
assert.deepEqual(ask({ to_lunar: "2033-12-22" }), { ok: lunar });
assert.deepEqual(ask({ to_gregorian: lunar }), { ok: "2033-12-22" });
const same = ask({ ziwei: { date: lunar, hour: 0, leap_month: "repeat" } }).ok;
const next = ask({ ziwei: { date: lunar, hour: 0, leap_month: "following" } }).ok;
assert.equal(same.palaces.life, "甲子");
assert.equal(next.palaces.life, "乙丑");
assert.equal(next.stars.zuo_fu, 3);
assert.equal(Object.keys(same.stars).length, 18);
chart.local = "2024-11-03T01:30:00";
chart.zone = { iana: "America/Chicago" };
assert.deepEqual(ask({ chart }), { error: "ambiguous_time" });

const annotated = ask({chart: {
  local: "2016-12-12T08:00:00", zone: {offset_seconds: 28800},
  clock: "civil", boundary: "midnight",
  details: {earth_growth: "fire", punishment: "open_chains"},
}}).ok.details;
assert.equal(annotated.pillars[2].growth.seated, "guan_dai");
assert.deepEqual(annotated.interactions.at(-1), {kind: "self_punishment", positions: ["day", "hour"]});

const ren = ask({ziwei: {
  date: {year: 2012, month: 4, leap: true, day: 1},
  hour: 0, leap_month: "following", transformations: "yun_zhong_qing",
}}).ok;
assert.equal(ren.transformations.ke, "zuo_fu");
assert.equal(ren.stars[ren.transformations.ke], 8);

for (const [leap_month, expected] of [["repeat",11], ["following",8]]) {
  const birth = ask({ziwei:{
    date:{year:2012, month:4, day:1, leap:true}, hour:3, leap_month,
    auxiliary:{horse:"counted_month"}, transformations:"quan_shu",
  }}).ok;
  assert.equal(birth.auxiliary.stars.tian_ma, expected);
  assert.equal(birth.transformations.ke, "tian_fu");
}

for (const [limits, second] of [["male", "parents"], ["female", "siblings"]]) {
  const result = ask({ziwei:{
    date:{year:1984, month:1, day:1, leap:false}, hour:0, leap_month:"repeat", limits,
  }}).ok;
  assert.equal(result.limits.ages[second].decade_start, 16);
}

const site = { local:"2000-01-01T12:00:00", zone:{offset_seconds:0}, longitude:0,
  latitude:51.5, ut1_minus_clock_seconds:0.355, delta_t_seconds:63.829 };
const angles = ask({ axes:site }).ok;
assert.ok(Math.abs(angles.tropical.ascendant - 24.29054815) < 1e-8);
assert.ok(Math.abs(angles.lahiri.ascendant - 0.43732579) < 1e-8);
assert.deepEqual(ask({ axes:{...site, latitude:90} }), {error:"undefined_axes"});
const {ut1_minus_clock_seconds, delta_t_seconds, ...autoSite} = site;
const auto = ask({estimated_axes:autoSite}).ok;
assert.equal(auto.time_model, "estimated");
assert.ok(Math.abs(auto.delta_t_seconds + auto.ut1_minus_clock_seconds - 64.184) < 1e-10);
const lights = ask({luminaries:{local:site.local, zone:site.zone}}).ok;
assert.equal(lights.ephemeris, "builtin");
assert.deepEqual(lights.nakshatra, {name:"Swati", number:15, pada:4});
assert.equal(load_de440s(new Uint8Array()), undefined);
assert.equal(load_civil_subset(new Uint8Array()), undefined);

const planets = { local:"2024-04-01T22:14:00", zone:{offset_seconds:0} };
assert.equal(ask({planets}).error, "ephemeris_required");
const epoch = { local:"2000-01-01T12:00:00", zone:{offset_seconds:0},
                corrections:{ut1_minus_clock_seconds:0, delta_t_seconds:0} };
assert.deepEqual(ask({varga:{division:30, longitude_deg:10, ascendant_deg:35}}).ok,
                 {division:30, part:3, sign:9, house:4});
const mean = ask({mean_nodes:epoch}).ok;
assert.equal(mean.node_model, "mean_iers_2003");
assert.ok(Math.abs(mean.ascending.tropical_deg - 125.0406850092) < 1e-8);
assert.equal(ask({true_nodes:epoch}).error, "ephemeris_required");
const span = {start_tt_seconds:0,end_tt_seconds:800,longitude:0,latitude:51.5,house_system:"whole_sign"};
assert.equal(ask({birth_changes:span}).error, "ephemeris_required");
assert.equal(ask({birth_changes:{...span,house_system:null}}).error, "invalid_request");
assert.equal(ask({birth_changes:{...span,include_placements:null}}).error, "invalid_request");
// Halfway through a 86401-second day. See tests/eop.rs.
const iers = {
  source_sha256:"d0d9c214fb11f4d1f9418f4075ec4310005f906674a0c4fa3a28232d4d9dd38d",
  today:{mjd:57753,dut1_seconds:-0.4077601,xp_arcsec:0.0814,yp_arcsec:0.263094,
    dut1_predicted:false,polar_motion_predicted:false},
  tomorrow:{mjd:57754,dut1_seconds:0.5912821,xp_arcsec:0.080504,yp_arcsec:0.263145,
    dut1_predicted:false,polar_motion_predicted:false}
};
const observe = {local:"2016-12-31T12:00:00.5",zone:{offset_seconds:0},naif:301,
                 longitude:121.5,latitude:31.2,height_m:0,orientation:{iers}};
assert.equal(ask({observe}).error,"ephemeris_required");
if (process.env.DE440S) {
  const kernel = load_de440s(await readFile(process.env.DE440S));
  const run = q => JSON.parse(kernel.calculate(JSON.stringify(q))).ok;
  const seen = run({observe});
  const local_events = {date:"2016-12-31",naif:10,longitude:0.86,latitude:0,height_m:0,
    altitude_deg:0,radius_km:0,refraction_deg:0,orientation:{iers}};
  const events = run({local_events});
  assert.equal(events.duration_seconds,86401);
  assert.equal(events.time_model,"iers");
  assert.equal(events.iers.mjd,57753);
  assert.equal(events.events.at(-1).kind,"lower_transit");
  assert.ok(events.events.at(-1).elapsed_seconds >= 86400);
  for (const [edit,code] of [[{altitude_deg:91},"invalid_event_search"],
      [{orientation:{iers:{...iers,tomorrow:undefined}}},"outside_eop"]]) {
    const q = {local_events:{...local_events,...edit}};
    assert.deepEqual(JSON.parse(kernel.calculate(JSON.stringify(q))),{error:code});
  }
  assert.equal(seen.time_model,"iers");
  assert.equal(seen.iers.fraction,0.5);
  assert.equal(seen.iers.source_sha256,iers.source_sha256);
  assert.equal(seen.iers.tai_minus_utc_seconds,36);
  assert.ok(Math.abs(seen.ut1_minus_clock_seconds+0.408239)<1e-14);
  assert.ok(Math.abs(seen.xp_arcsec-0.080952)<1e-14);
  for (const [edit,code] of [[{today:{...iers.today,dut1_seconds:1}},"invalid_dut1"],
      [{tomorrow:undefined},"outside_eop"],[{tomorrow:{...iers.tomorrow,mjd:57755}},"outside_eop"],
      [{source_sha256:"bogus"},"invalid_request"]]) {
    const q = {observe:{...observe,orientation:{iers:{...iers,...edit}}}};
    assert.deepEqual(JSON.parse(kernel.calculate(JSON.stringify(q))),{error:code});
  }
  // Geocentric J2000 Moon vector from tests/luminaries.rs.
  const input = {naif:301, center_naif:399, tdb_seconds:0};
  const moon = run({geometric_state:input});
  assert.equal(moon.frame,"J2000");
  assert.ok(Math.abs(moon.distance_km - 402448.63988732727) < 1e-8);
  assert.ok(Math.abs(moon.velocity_km_s[0] - 0.6435313877190327) < 1e-12);
  for (const [change,code] of [[{naif:499},"invalid_request"],[{center_naif:3},"invalid_request"],
                              [{tdb_seconds:4735368001},"outside_ephemeris"]]) {
    assert.deepEqual(JSON.parse(kernel.calculate(JSON.stringify({geometric_state:{...input,...change}}))),{error:code});
  }
  const sky = run({planets});
  if (process.env.DE440S_CIVIL) {
    const bytes = await readFile(process.env.DE440S_CIVIL);
    assert.equal(load_de440s(bytes), undefined);
    const subset = load_civil_subset(bytes);
    bytes.fill(0);
    assert.deepEqual(JSON.parse(subset.calculate(JSON.stringify({planets}))).ok, sky);
    assert.deepEqual(JSON.parse(subset.calculate(JSON.stringify({observe}))).ok, seen);
    assert.deepEqual(JSON.parse(subset.calculate(JSON.stringify({local_events}))).ok, events);
    const edge = {geometric_state:{...input, tdb_seconds:1673006400}};
    assert.deepEqual(JSON.parse(subset.calculate(JSON.stringify(edge))), {error:"outside_ephemeris"});
    subset.free();
  }
  assert.deepEqual(sky.bodies.map(p => p.naif), [10,301,199,299,4,5,6,7,8,9]);
  assert.equal(sky.bodies[2].tropical_motion, "direct");
  assert.equal(sky.bodies[2].lahiri_motion, "retrograde");
  assert.deepEqual(run({mean_nodes:epoch}), mean);
  const pair = run({true_nodes:epoch});
  assert.equal(pair.node_model, "osculating_de440s");
  assert.ok(Math.abs(pair.ascending.tropical_deg - 123.9540633243) < 1e-8);
  assert.equal(pair.tropical_motion, "retrograde");
  const site = {birth:epoch, longitude:0, latitude:51.5};
  const west = run({western_natal:{...site, house_system:"equal"}});
  assert.equal(west.cusps_deg[0], west.tropical.ascendant);
  assert.equal(west.bodies.length, 10);
  const strength = run({shadbala:{...site, latitude:0}});
  assert.equal(strength.clock.sunrise_date, "2000-01-01");
  assert.ok(Math.abs(strength.bodies[0].total_virupas - 529.62272092) < 1e-6);
  const charts = {a:site, b:site, house_system:"equal", aspect_orb_deg:0};
  const syn = run({western_synastry:charts});
  assert.equal(syn.aspects.length, 10);
  assert.equal(syn.overlays.length, 10);
  assert.ok(syn.aspects.every(x => x.a_naif === x.b_naif && !("phase" in x)));
  const composite = run({western_composite:charts});
  assert.deepEqual(composite.bodies, syn.a.bodies);
  assert.deepEqual(composite.cusps_deg, west.cusps_deg);
  const av = run({ashtakavarga:site});
  assert.equal(av.sarva.reduce((x, y) => x + y), 337);
  assert.ok(av.bodies.every(p => p.prastara.length === 8));
  const bhava = run({bhava_bala:{...site, latitude:0}});
  assert.equal(bhava.houses.length, 12);
  assert.equal(bhava.houses[0].adhipati, strength.bodies[5].total_virupas);
  const rel = {a:{...site, longitude:121.5, latitude:31.2}, house_system:"equal",
               b:{birth:{...epoch, local:"2000-03-18T00:00:00"}, longitude:-74, latitude:40.7}};
  const dav = run({western_davison:{...rel, method:"spherical", aspect_orb_deg:3}});
  assert.ok(Math.abs(dav.latitude - 78.505059843) < 1e-7);
  const moving = run({composite_transit_chart:{...rel, target_tt_seconds:760650954.022, aspect_orb_deg:1}});
  assert.equal(moving.aspects[0].composite_naif, 10);
  const passages = run({composite_transits:{...rel, naif:10, start_tt_seconds:778878232, end_tt_seconds:778878242}});
  assert.deepEqual(passages.events.map(h => h.axis).sort(), ["ascendant", "descendant"]);
  const ps = run({progressed_synastry:{...rel, method:"solar_arc", angle_method:"solar_arc_mc",
                                      target_tt_seconds:322178852.16, aspect_orb_deg:3}});
  assert.equal(ps.b.progressed_tt_seconds, 7473600);
  assert.ok(ps.both.aspects.some(h => h.phase === "applying"));
  assert.equal(ps.b_to_a.overlays.length, 10);
  const india = run({indian_natal:{...site, node_model:"true"}});
  assert.equal(india.rahu.lahiri_deg, pair.ascending.lahiri_deg);
  assert.equal(india.ketu.lahiri_deg, pair.descending.lahiri_deg);
  assert.equal(india.bodies.length, 7);
  assert.equal(india.ascendant.d9_house, 1);
  assert.equal(west.aspects, undefined);
  const placidus = {...site, house_system:"placidus", aspect_orb_deg:6};
  const detail = run({indian_natal:{...site, node_model:"true", yogas:true, vimsopaka:true}});
  assert.deepEqual(detail.yogas, [{yoga:"sunapha",naifs:[301,299]}, {yoga:"vosi",naifs:[10,299]}]);
  assert.equal(detail.bodies[0].vimsopaka.shadvarga, 14.6);
  assert.ok(detail.bodies.every(p => p.vimsopaka.divisions.length === 16));
  assert.ok(!("vimsopaka" in detail.rahu));
  const divided = run({indian_natal:{...site, node_model:"true", divisions:[30,9,60]}});
  for (const p of [divided.ascendant, ...divided.bodies, divided.rahu, divided.ketu]) {
    assert.deepEqual(p.divisions.map(v => v.division), [30,9,60]);
    assert.equal(p.divisions[1].house, p.d9_house);
    assert.equal(p.divisions[1].sign, p.d9_sign);
  }
  // Synthetic TT examples from docs/progressions.md.
  const progress = {birth:{...epoch, local:"2000-03-18T00:00:00"}, target_tt_seconds:322178852.16};
  const arc = run({western_progressions:{...progress, method:"solar_arc"}});
  const secondary = run({western_progressions:{...progress, method:"secondary", aspect_orb_deg:1}});
  assert.ok(Math.abs(arc.solar_arc_deg - 9.916566423) < 1e-7);
  assert.equal(arc.progressed_tt_seconds, 7473600);
  assert.deepEqual(arc.bodies[0], secondary.bodies[0]);
  assert.ok(secondary.aspects.length > 0);
  for (const [angle_method, house] of [["naibod_ra", 10], ["solar_arc_mc", 11]]) {
    const houses = {longitude:180, latitude:51.5, house_system:"placidus", angle_method};
    const placed = run({western_progressions:{...progress, method:"secondary", houses}});
    assert.equal(placed.houses.cusps_deg[9], placed.houses.tropical.midheaven);
    assert.equal(placed.bodies.find(p => p.naif === 6).house, house);
  }
  const progressedContacts = run({progression_events:{birth:{...epoch, local:"2000-02-12T00:00:00"},
    method:"secondary", naif:199, start_tt_seconds:3585600, end_tt_seconds:1672574400}});
  assert.deepEqual(progressedContacts.events.filter(h => h.natal_naif === 6 && h.angle_deg === 60)
    .map(h => h.kind), ["direct", "retrograde", "direct"]);
  const chartP = run({western_natal:placidus});
  assert.equal(chartP.cusps_deg[9], chartP.tropical.midheaven);
  assert.ok(chartP.aspects.length > 0);
  assert.deepEqual(chartP.aspects, run({western_natal:{...placidus, house_system:"equal"}}).aspects);
  const fail = edits => JSON.parse(kernel.calculate(JSON.stringify({
    western_natal:{...placidus, ...edits}
  }))).error;
  assert.equal(fail({latitude:75}), "undefined_houses");
  assert.equal(fail({aspect_orb_deg:11}), "invalid_aspect");
  const rays = run({indian_natal:{...site, node_model:"true", graha_drishti:true}});
  assert.deepEqual(rays.bodies[4].graha_drishti.map(r => r.count), [4,7,8]);
  assert.equal(rays.rahu.graha_drishti, undefined);
  const dasha = run({vimshottari:{birth:epoch,year:"days_360"}});
  assert.equal(dasha.year_seconds, 31104000);
  assert.equal(dasha.mahadashas.length, 9);
  for (const m of dasha.mahadashas) {
    assert.equal(m.antardashas.length, 9);
    assert.equal(m.antardashas[0].lord, m.lord);
    assert.equal(m.antardashas[8].end_us, m.end_us);
    assert.ok(Number.isSafeInteger(m.end_us));
  }
  const q = {naif:199,start_tt_seconds:765281139,end_tt_seconds:765282339,targets_deg:[27.2186187]};
  const contacts = run({tropical_events:q}).events;
  assert.deepEqual(contacts.map(e => e.kind), ["direct","station_retrograde","retrograde"]);
  const turn = run({lahiri_events:{...q, targets_deg:[]}}).events;
  assert.deepEqual(turn.map(e => e.kind), ["station_retrograde"]);
  assert.ok(turn[0].tt_seconds < contacts[1].tt_seconds);
  const window = {birth:epoch, start_tt_seconds:757367170, end_tt_seconds:757367190};
  const returns = run({solar_returns:window}).events;
  assert.equal(returns.length, 1);
  assert.deepEqual(run({western_transits:{...window,naif:10}}).events,
                   [{...returns[0],natal_naif:10,angle_deg:0}]);
  const own = {birth:{...epoch, local:"2000-01-01T12:00:02"}, start_tt_seconds:2, end_tt_seconds:3};
  assert.deepEqual(run({solar_returns:own}).events.map(e => e.tt_seconds), [2]);
  assert.deepEqual(run({western_transits:{...own,naif:10}}).events.map(e => e.tt_seconds), [2]);
  const crossing = {birth:epoch, naif:199, start_tt_seconds:765951140, end_tt_seconds:765951150};
  const entry = run({indian_transits:crossing}).events;
  assert.deepEqual(entry.map(e => [e.kind,e.sign,e.from_moon]), [["retrograde",12,6]]);
  const {stations, ...entries} = run({indian_events:{...crossing,start_tt_seconds:q.start_tt_seconds}});
  assert.deepEqual(entries.events,entry);
  assert.deepEqual(stations,turn);
  const boundary = {naif:199, start_tt_seconds:crossing.start_tt_seconds,
                    end_tt_seconds:crossing.end_tt_seconds, targets_deg:[0], include_signs:true};
  assert.equal(run({lahiri_events:boundary}).events[0].sign, 12);
  assert.deepEqual(run({tropical_events:{...q,include_signs:true}}).events,
                   contacts.map(e => ({...e,sign:null})));
  const changes = run({birth_changes:span}).changes;
  const detailed = run({birth_changes:{...span,include_placements:true}}).changes;
  assert.deepEqual(detailed.map(({before_placement,after_placement,...c}) => c), changes);
  const wrap = detailed.find(c => c.kind === "lahiri_pada");
  assert.deepEqual(wrap.before_placement, {number:27,pada:4,d1_sign:12,d9_sign:12});
  assert.deepEqual(wrap.after_placement, {number:1,pada:1,d1_sign:1,d9_sign:1});
  const asc = changes.find(c => c.kind === "tropical_sign");
  assert.equal(asc.naif, null);
  assert.equal(changes.filter(c => c.tt_seconds === asc.tt_seconds).length, 11);
  assert.deepEqual(run({birth_changes:{...span,start_tt_seconds:asc.tt_seconds}}).changes,
                   changes.filter(c => c.tt_seconds >= asc.tt_seconds));
  kernel.free();
} else {
  console.log("DE440S unset, skipping successful kernel calls");
}
