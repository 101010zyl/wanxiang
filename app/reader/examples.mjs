// Run with Node during packaging. Only synthetic inputs become public examples.
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {resolve,charts} from "./compute.mjs";

const {initSync,calculate,load_de440s} = await import(pathToFileURL(process.argv[2]));
initSync({module:readFileSync(process.argv[3])});
const handle = load_de440s(readFileSync(process.argv[4]));
if (!handle) throw Error("Expected original DE440s");
const plain = q => JSON.parse(calculate(JSON.stringify(q)));
const full = q => JSON.parse(handle.calculate(JSON.stringify(q)));
const civil = time => ({local:"2000-01-01T"+time+":00",zone:{iana:"Asia/Shanghai"}});
const samples = {};
for (const time of ["19:30","20:00","20:30"]) {
  const input = {birth:civil(time),site:{longitude:121.5,latitude:31.2},
    clock:"civil",boundary:"midnight",leap:"repeat",table:"quan_shu",houses:"whole_sign",
    nodes:"mean",layout:"south",model:"site"};
  const point = resolve(input,plain);
  // The last sample illustrates the exclusive endpoint, outside the search.
  point.window = {start_tt_seconds:plain({to_tt:civil("19:30")}).ok.tt_seconds,
    end_tt_seconds:plain({to_tt:civil("20:30")}).ok.tt_seconds};
  const row = charts(input,point,plain,full);
  for (const key of ["chart","ziwei","west","india","strength","lights","scan"]) {
    if (!row[key]?.ok) throw Error(key);
  }
  if (row.scan.ok.changes.length !== 4) throw Error("Check example boundaries");
  samples[time] = row;
}
handle.free();
console.log(JSON.stringify(samples));
