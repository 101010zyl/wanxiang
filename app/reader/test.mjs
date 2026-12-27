import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { initSync, calculate, load_de440s } from "../../bindings/target/web/wanxiang_bindings.js";
import { resolve, charts } from "./compute.mjs";

const wasm = new URL("../../bindings/target/web/wanxiang_bindings_bg.wasm", import.meta.url);
initSync({module:readFileSync(wasm)});
const plain = q => JSON.parse(calculate(JSON.stringify(q)));

// Chicago skips 02:30 in March and repeats 01:30 in November.
const chicago = local => ({local,zone:{iana:"America/Chicago"}});
const gap = chicago("2024-03-10T02:30:00"), fold = chicago("2024-11-03T01:30:00");
assert.equal(resolve({birth:gap},plain).error,"nonexistent_time");
assert.equal(resolve({birth:fold},plain).error,"ambiguous_time");
const start = chicago("2024-11-03T00:00:00"), end = chicago("2024-11-04T00:00:00");
assert.deepEqual(resolve({birth:start,interval:[start,fold]},plain),
  {error:"ambiguous_time",endpoint:"终点"});
assert.equal(resolve({birth:start,interval:[start,end]},plain).error,"duration"); // 25 hours

const day = (a,b) => {
  const interval = [a,b].map(d => ({local:d+"T00:00:00",zone:{offset_seconds:0}}));
  return {birth:interval[0],interval};
};
const roundedDay = day("1995-10-01","1995-10-02");
assert.ok(resolve(roundedDay,plain).window);
assert.equal(resolve(day("2016-12-31","2017-01-01"),plain).error,"duration");
assert.equal(resolve(day("1965-07-01","1965-07-02"),plain).error,"duration");

// app/design.md projects the same instant to fixed +08 for Zi Wei only.
const ny = time => ({local:"2000-01-01T"+time+":00",zone:{offset_seconds:-18000}});
for (const [time,early,date,hour] of [
  ["09:59",true,"2000-01-01",11], ["10:00",false,"2000-01-01",0],
  ["10:00",true,"2000-01-02",0], ["11:30",true,"2000-01-02",0],
]) {
  const point = resolve({birth:ny(time),early},plain);
  assert.deepEqual([point.date,point.hour],[date,hour]);
}
const read = (input,full) => charts(input,resolve(input,plain),plain,full);
const unknown = {unknown:true,date:"2000-01-01"};
const lunar = {year:1999,month:11,day:25,leap:false};
assert.deepEqual(read(unknown),{input:unknown,resolved:{date:unknown.date},lunar:{ok:lunar}});

// Synthetic Shanghai record and expected readings from app/design.md.
const shanghai = time => ({local:"2000-01-01T"+time+":00",zone:{iana:"Asia/Shanghai"}});
const base = {birth:shanghai("20:00"),clock:"civil",boundary:"midnight",leap:"repeat",table:"quan_shu"};
const basic = read(base);
assert.deepEqual(basic.chart.ok.pillars,["己卯","丙子","戊午","壬戌"]);
assert.equal(basic.ziwei.ok.palaces.life,"丙寅");
assert.equal(basic.ziwei.ok.body,"甲戌");
assert.equal(basic.lights.ok.ephemeris,"builtin");
assert.equal(basic.axes,undefined);
assert.equal(basic.chart.ok.luck,undefined);
assert.equal(basic.ziwei.ok.limits,undefined);
// 己 is yin, so male runs backward and female forward. Manual direction affects BaZi only.
for (const [sex,direction] of [["male","reverse"],["female","forward"]]) {
  const r = read({...base,sex});
  assert.equal(r.chart.ok.luck.direction,direction);
  assert.equal(r.ziwei.ok.limits.decade_direction,direction);
}
const manual = read({...base,sex:"male",direction:"forward"});
assert.equal(manual.chart.ok.luck.direction,"forward");
assert.equal(manual.ziwei.ok.limits.decade_direction,"reverse");

if (process.env.DE440S) {
  const kernel = load_de440s(readFileSync(process.env.DE440S));
  assert.ok(kernel);
  const full = q => JSON.parse(kernel.calculate(JSON.stringify(q)));
  const input = {...base,site:{longitude:121.5,latitude:31.2},houses:"whole_sign",nodes:"mean"};
  const interval = [shanghai("19:30"),shanghai("20:30")];
  assert.ok(resolve({birth:interval[0],interval},plain).window);
  assert.equal(resolve({birth:interval[1],interval},plain).error,"hypothesis");
  const r = read({...input,interval},full);
  assert.equal(r.lights.ok.ephemeris,"de440s");
  const moon = r.west.ok.bodies[1], sidereal = r.india.ok.bodies[1];
  assert.deepEqual([moon.naif,moon.sign,moon.house],[301,8,4]);
  assert.deepEqual([sidereal.d1_sign,sidereal.d1_house,sidereal.d9_sign,sidereal.d9_house],[7,4,12,2]);
  assert.equal(r.strength.ok.houses[0].total_virupas.toFixed(3),"633.707");
  const changes = r.scan.ok.changes;
  assert.deepEqual(changes.map(c => c.after_placement.d9_sign),[10,11,12,1]);
  assert.deepEqual(changes.map(c => c.after_placement.d1_sign),[4,4,4,5]);
  assert.equal(r.labels.at(-1).ok.local.slice(11,16),"20:23");
  const first = read({...input,birth:interval[0]},full), last = read({...input,birth:interval[1]},full);
  assert.deepEqual([first,r,last].map(x => x.india.ok.ascendant.d9_sign),[9,11,1]);
  const equal = read({...input,houses:"equal"},full).west.ok.bodies[1];
  assert.deepEqual([equal.sign,equal.house],[8,3]);
  const polar = read({...input,houses:"placidus",site:{longitude:0,latitude:75}},full);
  assert.equal(polar.west.error,"undefined_houses");
  assert.ok(polar.india.ok);
  const all = read({...input,...roundedDay},full);
  assert.ok(all.scan.ok.changes.length > 0);
  assert.ok(all.scan.ok.changes.every((row,k,rows) =>
    row.tt_seconds >= all.resolved.window.start_tt_seconds && row.tt_seconds < all.resolved.window.end_tt_seconds &&
    (!k || row.tt_seconds >= rows[k-1].tt_seconds)));
  kernel.free();
}
