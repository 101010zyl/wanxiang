// Input times are civil labels. Resolve the selected instant and both endpoints separately.
export function resolve(input, plain) {
  if (input.unknown) return {date:input.date};
  const instant = plain({to_tt:input.birth});
  if (instant.error) return instant;
  const {unix_seconds, tt_seconds} = instant.ok;
  const east = new Date((unix_seconds+28800)*1000);
  const hour = Math.floor((east.getUTCHours()+1)%24/2);
  const label = east.toISOString().slice(0,19);
  if (input.early && east.getUTCHours() === 23) east.setUTCDate(east.getUTCDate()+1);
  const result = {instant:instant.ok, date:east.toISOString().slice(0,10), label, hour};
  if (input.interval) {
    const [a,b] = input.interval.map(birth => plain({to_tt:birth}));
    if (a.error || b.error) return {error:a.error || b.error, endpoint:a.error ? "起点" : "终点"};
    const start = a.ok.tt_seconds, end = b.ok.tt_seconds;
    // Double-precision TT endpoints can place a UTC day nanoseconds over the limit.
    const civilDay = a.ok.time_model !== "historical" &&
      b.ok.unix_seconds-a.ok.unix_seconds === 86400 && end-start < 86400.000001;
    if (!(end > start && (end-start <= 86400 || civilDay))) return {error:"duration"};
    if (!(start <= tt_seconds && tt_seconds < end)) return {error:"hypothesis"};
    result.window = {start_tt_seconds:start, end_tt_seconds:end};
  }
  return result;
}

export function charts(input, resolved, plain, full) {
  const {birth,site,clock,boundary,sex,direction,houses,nodes,leap,table} = input;
  const {date,hour,window} = resolved;
  const lunar = plain({to_lunar:date});
  const out = {input,resolved,lunar};
  if (input.unknown) return out;

  const chart = {...birth,clock:clock==="civil" ? clock : {[clock]:site.longitude},boundary,
    details:{earth_growth:"fire",punishment:"closed_cycles"}};
  if (direction || sex) chart.luck = direction || sex;
  out.chart = plain({chart});
  if (out.chart.error && chart.luck) {
    out.luckError = out.chart.error;
    delete chart.luck;
    out.chart = plain({chart});
  }
  out.ziwei = lunar.error ? lunar : plain({ziwei:{date:lunar.ok,hour,leap_month:leap,
    transformations:table,auxiliary:{horse:"birth_year"},...(sex && {limits:sex})}});
  out.lights = (full || plain)({luminaries:birth});
  if (!site) return out;
  out.axes = plain({estimated_axes:{...birth,...site}});
  if (!full) return out;
  out.west = full({western_natal:{birth,...site,house_system:houses,aspect_orb_deg:6}});
  out.india = full({indian_natal:{birth,...site,node_model:nodes,graha_drishti:true}});
  if (out.india.ok) out.strength = full({bhava_bala:{birth,...site}});
  if (window) {
    const {start_tt_seconds:start,end_tt_seconds:end} = window;
    const scan = (lo,hi) => full({birth_changes:{...site,start_tt_seconds:lo,end_tt_seconds:hi,
      house_system:houses,include_placements:true}});
    // Split the rounding case into adjacent half-open searches without clipping an endpoint.
    if (end-start > 86400) {
      const mid = start+43200;
      const a = scan(start,mid), b = scan(mid,end);
      out.scan = a.error ? a : b.error ? b : {ok:{...a.ok,changes:a.ok.changes.concat(b.ok.changes)}};
    } else out.scan = scan(start,end);
    if (out.scan.ok) out.labels = out.scan.ok.changes.map(e =>
      plain({from_tt:{tt_seconds:e.tt_seconds,zone:birth.zone}}));
  }
  return out;
}
