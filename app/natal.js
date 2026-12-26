const phaseNames = {applying:"入相", separating:"出相", exact:"正相", unresolved:"待定"};
const aspects = {0:"合相", 60:"六合", 90:"刑相", 120:"拱相", 180:"对冲"};
const natalNames = {...bodyNames, rahu:"罗睺", ketu:"计都", ascendant:"上升"};

function aspectPanel(west) {
  const marks = {0:"合", 60:"六", 90:"刑", 120:"拱", 180:"冲"};
  const short = id => id === 10 ? "日" : bodyNames[id][0];
  const head = west.bodies.map(b => `<th scope="col">${short(b.naif)}</th>`).join("");
  const rows = west.bodies.map((b,i) => {
    const cells = west.bodies.map((a,j) => {
      if (i <= j) return `<td class="blank">${i === j ? "·" : ""}</td>`;
      const hit = west.aspects.find(h => h.a_naif === a.naif && h.b_naif === b.naif);
      return hit ? `<td data-angle="${hit.angle_deg}">${marks[hit.angle_deg]}</td>` : "<td></td>";
    });
    return `<tr><th scope="row">${short(b.naif)}</th>${cells.join("")}</tr>`;
  });
  const list = west.aspects.map(h => {
    const orb = h.orb_deg > 0 && h.orb_deg < 0.001 ? "&lt;0.001" : h.orb_deg.toFixed(3);
    return `<li><b>${bodyNames[h.a_naif]} · ${bodyNames[h.b_naif]}</b>
      <span>${aspects[h.angle_deg]} ${h.angle_deg}°</span><span>${orb}° · ${phaseNames[h.phase]}</span></li>`;
  });
  return `<section class="paper aspects"><h3>主要相位 <small>容许度 ${west.aspect_orb_deg}°</small></h3>
    <div class="pairs"><table class="aspect-matrix" aria-label="相位矩阵"><thead><tr><td></td>${head}</tr></thead>
      <tbody>${rows.join("")}</tbody></table>
      <div>${list.length ? `<p>天体组合 · 相位角 · 实际偏差与趋势</p><ol>${list.join("")}</ol>`
        : "<p>在所选容许度内没有主要相位。</p>"}</div></div>
    <p>合为 0°，六为 60°，刑为 90°，拱为 120°，冲为 180°。入相指偏差正在缩小，出相指偏差正在增大。</p></section>`;
}

function westernChart(west) {
  const axes = [["ascendant","上升 ASC"],["descendant","下降 DSC"],["midheaven","天顶 MC"],["imum_coeli","天底 IC"]];
  const angles = axes.map(([key,label]) => `<div>${label}<span>${inSign(west.tropical[key])}</span></div>`);
  const bodies = west.bodies.map(b => `<tr data-body="${b.naif}"><th scope="row"><button type="button">${bodyNames[b.naif]}</button></th>
    <td>${inSign(b.tropical_deg)}</td><td>第 ${b.house} 宫</td>
    <td class="${b.tropical_motion}">${rateLabel(b.tropical_deg_per_day, b.tropical_motion)}</td></tr>`);
  const cusps = west.cusps_deg.map((deg,i) => `<li><b>${i+1} 宫</b> ${inSign(deg)}</li>`);
  return `<section class="paper natal-wheel"><div>${westernWheel(west)}</div>
    <div class="cardinal">${angles.join("")}</div>
    <p>圆点标记实际黄经，星名依间距错开。点选星名查看黄经换算。金线表示合相，青线表示六合与拱相，红线表示刑相与对冲。</p></section>
    ${inspector}
    <section class="paper placements"><h3>天体落宫 <small>回归黄道</small></h3>
    <table id="western-positions" aria-label="西洋本命天体落宫"><thead><tr>
      <th scope="col">天体</th><th scope="col">星座与度数</th><th scope="col">宫位</th><th scope="col">黄经速度</th>
    </tr></thead><tbody>${bodies.join("")}</tbody></table></section>
    <section class="paper cusps"><h3>十二宫头 <small>${option("house_system")}</small></h3>
    <ol>${cusps.join("")}</ol></section>${aspectPanel(west)}`;
}

function indianChart(india, layout, points) {
  const boards = ["d1","d9"].map(d => `<figure><figcaption>${d === "d1" ? "D1 本命盘" : "D9 九分盘"}</figcaption>
    ${vargaChart(india,d,layout)}</figure>`);
  const division = (p,d) => `<td><strong>${signs[p[d+"_sign"]-1]}座</strong> ${p[d+"_house"]} 宫</td>`;
  const positions = points.map(([key,p]) => {
    const n = p.nakshatra;
    const motion = p.lahiri_motion ? `<small class="${p.lahiri_motion}">${motions[p.lahiri_motion]}</small>` : "";
    return `<tr data-body="${key}"><th scope="row"><button type="button">${natalNames[key]}</button></th>
      <td>${degrees(p.lahiri_deg)}${motion}</td>
      <td>第 ${n.number} 宿 · ${n.pada} 足<small lang="en">${n.name}</small></td>
      ${division(p,"d1")}${division(p,"d9")}</tr>`;
  });
  const drishti = india.bodies.map(b => {
    const targets = b.graha_drishti.map(d => {
      const occupants = points.filter(([k,p]) => k !== "ascendant" && p.d1_sign === d.sign);
      const names = occupants.map(([k]) => natalNames[k]).join("、") || "空宫";
      return `<li>${d.count} 位 → ${signs[d.sign-1]}座 ${d.house} 宫 <span>${names}</span></li>`;
    });
    return `<div><dt>${bodyNames[b.naif]}</dt><dd><ul>${targets.join("")}</ul></dd></div>`;
  });
  return `<section class="paper divisions"><div>${boards.join("")}</div>
    <p>升为上升，罗为罗睺，计为计都。点选星体查看黄经换算。${layout === "south" ? "南印盘按顺时针排列星座。" : "北印盘从上方第一宫逆时针数宫。"}每张盘从自己的上升星座起算第一宫。</p></section>
    ${inspector}
    <section class="paper placements"><h3>月宿与分盘 <small>恒星黄道 · 整宫制</small></h3>
    <table id="indian-positions" aria-label="印度本命月宿和分盘"><thead><tr>
      <th scope="col">位置</th><th scope="col">恒星黄经</th><th scope="col">月宿与足</th>
      <th scope="col">D1</th><th scope="col">D9</th></tr></thead><tbody>${positions.join("")}</tbody></table></section>
    <section class="paper drishti"><h3>行星投射 <small>D1 · Graha drishti</small></h3>
    <p>从天体所在星座算第 1 位。下表列出七曜的完整投射、目标宫位和宫内星体。罗睺与计都只列作受照点。</p>
    <dl>${drishti.join("")}</dl></section>`;
}

const inspector = `<section class="paper inspect"><label>查看黄经换算<select id="point"></select></label>
  <div id="insight" class="origins" aria-live="polite"></div>
  <p>角度显示至 0.001°，分界按完整精度判断。临近分界时，出生时刻与模型差异都可能改变结果。</p>
</section>`;

function inspectPoint(points, shift) {
  const picker = el("point");
  for (const [key] of points) picker.add(new Option(natalNames[key],key));
  picker.value = "301";
  picker.onchange = () => {
    const key = picker.value;
    const [,p] = points.find(([id]) => String(id) === key);
    const name = natalNames[key];
    const detail = p.nakshatra
      ? `第 ${p.nakshatra.number} 宿 ${p.nakshatra.name} · 第 ${p.nakshatra.pada} 足。D1 在${signs[p.d1_sign-1]}座第 ${p.d1_house} 宫，D9 在${signs[p.d9_sign-1]}座第 ${p.d9_house} 宫。`
      : `${name}在回归黄道第 ${p.house} 宫。${p.naif >= 4 && p.naif <= 9 ? "位置取行星系统质心。" : "位置取天体中心。"}`;
    const tropical = p.tropical_deg;
    el("insight").innerHTML = `<div><p>${name} · 回归黄经 ${degrees(tropical)} · ${inSign(tropical)}</p>
      <p>减去 Lahiri 岁差值 ${shift.toFixed(3)}°${tropical < shift ? "，再加 360°" : ""}</p>
      <p>恒星黄经 ${degrees(p.lahiri_deg)} · ${inSign(p.lahiri_deg)}</p><p>${detail}</p></div>
      ${signScale(tropical,shift,name)}`;
    for (const element of el("result").querySelectorAll("[data-body],[data-point]")) {
      element.classList.toggle("selected", (element.dataset.body ?? element.dataset.point) === key);
    }
  };
  el("result").querySelector(".natal").onclick = event => {
    const mark = event.target.closest(".wheel [data-body], .varga [data-point], tr[data-body] button");
    if (!mark) return;
    picker.value = mark.dataset.body ?? mark.dataset.point ?? mark.closest("tr").dataset.body;
    picker.onchange();
    if (mark.tagName === "BUTTON") picker.focus({preventScroll:true});
    picker.closest("section").scrollIntoView({block:"nearest"});
  };
  picker.onchange();
}

function natalReport(data, site, kernel) {
  const west = data.mode === "western";
  const request = west
    ? {western_natal:{...site,house_system:data.house_system,aspect_orb_deg:Number(data.aspect_orb_deg)}}
    : {indian_natal:{...site,node_model:data.node_model,graha_drishti:true}};
  const result = ask(request,kernel);
  const points = result.bodies.map(b => [b.naif,b]);
  if (!west) {
    const asc = result.lahiri.ascendant;
    points.unshift(["ascendant",{...result.ascendant,lahiri_deg:asc,tropical_deg:ask({estimated_axes:{
      ...site.birth,longitude:site.longitude,latitude:site.latitude}}).tropical.ascendant}]);
    points.push(["rahu",result.rahu],["ketu",result.ketu]);
  }
  const rule = west ? `回归黄道 · ${option("house_system")} · 容许度 ${result.aspect_orb_deg}°`
    : `Lahiri · ${option("node_model")} · ${option("layout")}`;
  el("title").textContent = west ? "西洋本命盘" : "印度本命盘";
  el("result").innerHTML = skyHeader(site.birth,site,result) + `
    <p class="ephemeris"><b>${rule}</b> · JPL DE440s</p>
    <div class="natal">${west ? westernChart(result) : indianChart(result,data.layout,points)}</div>`;
  inspectPoint(points, result.lahiri_deg);
  enableExport(data.mode, {schema:"wanxiang.natal.v1", request, result});
}

function enableExport(mode, record) {
  el("save").onclick = () => {
    const chart = {wasm_sha256:"@digest", ...record};
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([JSON.stringify(chart,null,2)],{type:"application/json"}));
    link.download = "Wanxiang-" + mode + ".json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };
  el("save").hidden = false;
}
