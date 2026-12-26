function periodPanel(dasha, birthTT, startTT, endTT, clock) {
  const {mahadashas, nakshatra:n, year_seconds} = dasha;
  const first = mahadashas[0];
  const ids = {sun:10, moon:301, mercury:199, venus:299, mars:4, jupiter:5, saturn:6};
  const ruler = p => natalNames[ids[p.lord] ?? p.lord];
  const tt = us => birthTT + us / 1e6;
  const active = p => tt(p.start_us) <= startTT && startTT < tt(p.end_us);
  const marks = p => (p.start_us <= 0 && 0 < p.end_us ? "<em>出生</em>" : "")
    + (active(p) ? "<em>查询起点</em>" : "");
  const current = mahadashas.find(active);
  const atStart = current ? `查询起点为${ruler(current)}大运 · ${ruler(current.antardashas.find(active))}分运。` : "";
  const rows = [];
  const blocks = mahadashas.map(major => {
    const title = ruler(major) + "大运";
    const dates = [clock(tt(major.start_us)), ...major.antardashas.map(p => clock(tt(p.end_us)))];
    const minors = major.antardashas.map((p,i) => {
      // The first subperiod also marks the start of its major period.
      const start = tt(p.start_us);
      if (startTT <= start && start < endTT) {
        rows.push({tt:start, group:"dasha", label:`${title} · ${ruler(p)}分运`});
      }
      return `<tr><th scope="row">${ruler(p)}${marks(p)}</th><td>${dates[i]}</td><td>${dates[i+1]}</td></tr>`;
    });
    return `<details${major === (current ?? first) ? " open" : ""}>
      <summary><strong>${title}</strong>${marks(major)} ${dates[0]} 至 ${dates.at(-1)}</summary>
      <table aria-label="${title}的九段分运"><thead><tr>
        <th scope="col">分运</th><th scope="col">起（含）</th><th scope="col">止（不含）</th>
      </tr></thead><tbody>${minors.join("")}</tbody></table></details>`;
  });
  const years = first.end_us / 1e6 / year_seconds;
  const balance = years < 0.001 ? "不足 0.001" : "约 " + years.toFixed(3);
  const clipped = startTT < tt(first.start_us) || endTT > tt(mahadashas.at(-1).end_us);
  const html = `<section class="paper periods"><h3>印度大运与分运 <small>Vimshottari · 120 年 · 每年 ${year_seconds / 86400} 日</small></h3>
    <p>出生月宿为第 ${n.number} 宿 ${n.name} · 第 ${n.pada} 足，${ruler(first)}大运还剩${balance} 年。${atStart}${clipped ? "查询区间超出本轮的部分不列交运。" : ""}</p>
    ${blocks.join("")}</section>`;
  return {html, rows};
}
