// The worker owns the verified file between searches. Terminating it cancels a synchronous WASM call.
function searchEvents(file, requests) {
  const fresh = !loaded;
  if (fresh) loaded = {file, worker:new Worker("@worker", {type:"module"})};
  const {worker} = loaded;
  return new Promise((resolve, reject) => {
    loaded.cancel = resolve;
    function finish(error, results) {
      if (loaded?.worker !== worker) return;
      loaded.cancel = null;
      worker.onmessage = worker.onerror = worker.onmessageerror = null;
      if (error) {
        discardKernel();
        reject(new Error(errors[error] || "后台计算失败，请检查浏览器是否支持模块工作线程。"));
      } else resolve(results);
    }
    worker.onerror = worker.onmessageerror = () => finish("worker");
    worker.onmessage = ({data}) => {
      if (data.completed) el("status").textContent = `正在计算时间轴 · ${data.completed} / ${requests.length}`;
      else finish(data.error, data.results);
    };
    try {
      worker.postMessage(fresh ? {module:wasmModule,file,requests} : {requests});
    } catch {
      finish("worker");
    }
  });
}

function searchRequests(data) {
  const z = zone(data.zone);
  const clocks = [];
  function resolve(local, field) {
    const request = {to_tt:{local:local.length === 16 ? local + ":00" : local, zone:z}};
    try {
      const result = ask(request);
      clocks.push({request,result});
      return result.tt_seconds;
    } catch (error) {
      if (error.cause === "ambiguous_time") {
        const names = data.mode === "timeline" ? "出生时间和两个端点" : "两个端点";
        throw new Error(`${field} · 调钟时当地时间出现两次。请选择无歧义的时间，或把${names}全部换算到同一个已知的 UTC 偏移后再填写。`);
      }
      throw new Error(field + " · " + error.message);
    }
  }
  const start = resolve(data.start,"起点");
  const end = resolve(data.end,"终点");
  const scan = data.mode === "sensitivity";
  if (end <= start) throw new Error("终点须晚于起点。");
  if (end - start > (scan ? 1 : 366)*86400) {
    throw new Error(`区间超过 ${scan ? "24 小时" : "366 天"}。调钟或闰秒也会改变时长，请缩短查询区间。`);
  }
  // The search range is defined in TT. A valid local year can straddle either end.
  const span = {start_tt_seconds:Math.max(start,-3155716800), end_tt_seconds:Math.min(end,1672574400)};
  if (span.end_tt_seconds <= span.start_tt_seconds) throw new Error("整个区间都超出了星历查询范围。");
  const requests = [];
  if (scan) {
    const latitude = Number(data.latitude);
    if (Math.abs(latitude) > 66) throw new Error(errors.unsupported_latitude);
    requests.push({birth_changes:{...span,longitude:Number(data.longitude),latitude,house_system:data.house_system}});
  } else {
    const birth = civilInput(data);
    resolve(birth.local,"出生时间");
    requests.push({vimshottari:{birth,year:data.year}}, {solar_returns:{birth,...span}});
    const targets_deg = signs.map((_,i) => i*30);
    for (const naif of data.moving === "all" ? movingBodies : [Number(data.moving)]) {
      requests.push({western_transits:{birth,naif,...span}}, {tropical_events:{naif,...span,targets_deg}});
      if (![7,8,9].includes(naif)) {
        requests.push({indian_transits:{birth,naif,...span}}, {lahiri_events:{naif,...span,targets_deg:[]}});
      }
    }
  }
  return {clocks,requests,span,zone:z};
}

function localLabel(tt, zone) {
  const {ok,error} = JSON.parse(calculate(JSON.stringify({from_tt:{tt_seconds:tt,zone}})));
  if (error) {
    const reason = {leap_second:"闰秒",clock_gap:"时标间隙",out_of_range:"超出日期范围"}[error];
    if (!reason) throw new Error(errors[error] || "无法换算当地时间。");
    return `${reason} <small>TT ${tt} 秒</small>`;
  }
  const local = pretty(ok.local.slice(0,19)) + "." + String(Math.floor(ok.nanosecond/1e6)).padStart(3,"0");
  const shift = offset(ok.offset_seconds, ok.time_model === "historical" ? "UT1" : "UTC");
  return `<time>${local}</time> <small>${shift}${ok.time_model === "projected" ? " · 推算" : ""}</small>`;
}

function transitRows(operation, {naif, events}) {
  const indian = operation === "indian_transits" || operation === "lahiri_events";
  const group = operation === "solar_returns" ? "return" : indian ? "indian" : "western";
  const rows = [];
  for (const event of events) {
    const {kind,longitude_deg:deg,angle_deg,natal_naif,sign,from_moon} = event;
    let action;
    if (operation === "western_transits") {
      // The sole copy of this conjunction comes from solar_returns, even when another body is selected.
      if (naif === 10 && natal_naif === 10 && angle_deg === 0) continue;
      action = `与本命${bodyNames[natal_naif]}${aspects[angle_deg]} ${angle_deg}°`;
    } else if (operation === "solar_returns") {
      action = "返照 · 与本命太阳合相 0°";
    } else if (kind.startsWith("station_")) {
      action = (kind === "station_direct" ? "驻点转顺" : "驻点转逆") + " · " + degrees(deg);
    } else if (kind === "grazing") {
      action = `接近 ${deg}° 分界`;
    } else if (indian) {
      action = `进入${signs[sign-1]}座 · 距本命月亮第 ${from_moon} 位`;
    } else {
      const index = (deg/30 + (kind === "retrograde" ? 11 : 0)) % 12;
      action = `进入${signs[index]}座`;
    }
    const direction = kind === "grazing" ? "可能相切，穿越待定" : motions[kind];
    rows.push({tt:event.tt_seconds, group, label:bodyNames[naif] + action + (direction ? " · " + direction : "")});
  }
  return rows;
}

function sensitivityRow({tt_seconds,naif,kind,before,after,grazing}) {
  function placement(n) {
    if (kind === "house") return `第 ${n} 宫`;
    if (kind === "tropical_sign") return signs[n-1] + "座";
    const i = n-1;
    return `第 ${Math.floor(i/4)+1} 宿 ${i%4+1} 足 · D1 ${signs[Math.floor(i/9)]} · D9 ${signs[i%12]}`;
  }
  const origin = kind === "lahiri_pada" ? "恒星" : "回归";
  const change = grazing ? " 或 " : " → ";
  const label = `${origin} · ${bodyNames[naif] ?? "上升"} ${placement(before)}${change}${placement(after)}`;
  return {tt:tt_seconds,group:"sensitivity",label:label + (grazing ? " · 可能相切，穿越待定" : "")};
}

function timeReport(data, {clocks,requests,span,zone}, results) {
  const scan = data.mode === "sensitivity";
  const start = clocks[0].result.tt_seconds, end = clocks[1].result.tt_seconds;
  const clock = tt => localLabel(tt, zone);
  const calculations = requests.map((request,i) => ({request,result:results[i]}));
  const rows = [];
  let extra = "";
  for (const {request,result} of calculations) {
    if (request.vimshottari) {
      const panel = periodPanel(result,clocks[2].result.tt_seconds,start,end,clock);
      extra = panel.html;
      rows.push(...panel.rows);
    } else if (request.birth_changes) {
      rows.push(...result.changes.map(sensitivityRow));
    } else rows.push(...transitRows(Object.keys(request)[0], result));
  }
  rows.sort((a,b) => a.tt-b.tt);
  const groups = {western:"西洋",indian:"印度",return:"返照",dasha:"大运",sensitivity:"分界"};
  const body = rows.map(({tt,group,label}) =>
    `<tr data-tt="${tt}" data-group="${group}"><td>${clock(tt)}</td><th scope="row">${groups[group]}</th><td>${label}</td></tr>`);
  const site = scan ? `经度 ${data.longitude}° · 纬度 ${data.latitude}° · ${option("house_system")}` :
    `出生 ${pretty(clocks[2].request.to_tt.local)} · ${option("moving")}`;
  el("title").textContent = scan ? "出生时间敏感性" : "行运与大运时间轴";
  el("subtitle").textContent = `${site} · ${data.zone}`;
  const model = scan ? "回归黄道看星座与宫位，Lahiri 恒星黄道看月宿、足及 D1、D9 星座。"
    : "西洋采用回归黄道，列精确相位、换座和驻点。印度七曜采用 Lahiri 恒星黄道，从本命月亮所在星座数第 1 位。";
  const warning = [];
  if (start < span.start_tt_seconds || end > span.end_tt_seconds) {
    warning.push(`星历仅搜索 J2000 起算的 TT ${span.start_tt_seconds} 至 ${span.end_tt_seconds} 秒。所选区间超出部分没有天文事件结果。`);
  }
  if (clocks.some(c => c.result.time_model === "projected")) warning.push("推算时段假设没有新增闰秒，实际时刻可能改变。");
  if (scan && rows.some((r,i) => i && r.tt - rows[i-1].tt < .001)) warning.push("间隔不足 1 毫秒的变化不区分先后。");
  if (!scan && [7,8,9].includes(Number(data.moving))) warning.push("印度行运只列七曜。所选天体仅计算西洋行运。");
  const filters = scan ? "" : Object.keys(groups).filter(g => g !== "sensitivity").map(g =>
    `<button type="button" data-filter="${g}" aria-pressed="false">${groups[g]} ${rows.filter(r => r.group === g).length}</button>`).join("");
  el("result").innerHTML = `<div class="timeline">
    <p class="ephemeris"><b>${pretty(clocks[0].request.to_tt.local)} 至 ${pretty(clocks[1].request.to_tt.local)}</b> 含起点，不含终点。${model}</p>
    ${warning.map(w => `<p class="notice">${w}</p>`).join("")}
    <section class="paper event-list">
      <div class="event-tabs"><button type="button" data-filter="all" aria-pressed="true">全部 ${rows.length}</button>${filters}</div>
      <div class="event-scroll" tabindex="0" role="region" aria-label="按时间排列的结果">
      <table id="events" aria-label="区间内的变化"><thead><tr><th>当地时间</th><th>类别</th><th>变化</th></tr></thead>
      <tbody>${body.join("")}</tbody></table></div>
      <p id="empty-events"${rows.length ? " hidden" : ""}>所选范围内没有这类变化。</p>
    </section>${extra}</div>`;
  el("rules").textContent = "JPL DE440s · 按 TT 排序，逐条换算当地时间。时间截到毫秒，不代表实测精度。显示的 TT 秒从 2000-01-01 12:00 TT 起算。导出包含全部计算，筛选只影响显示和打印。";
  const buttons = el("result").querySelectorAll("[data-filter]");
  for (const button of buttons) button.onclick = () => {
    for (const b of buttons) b.setAttribute("aria-pressed",String(b === button));
    const group = button.dataset.filter;
    let count = 0;
    for (const row of el("events").tBodies[0].rows) {
      row.hidden = group !== "all" && row.dataset.group !== group;
      if (!row.hidden) count++;
    }
    el("empty-events").hidden = count > 0;
    el("events").parentElement.scrollTop = 0;
  };
  enableExport(data.mode, {schema:`wanxiang.${data.mode}.v1`, calculations:[...clocks,...calculations]});
}
