# Four charts from one birth record

This is the browser-only reader for a static host. The [single-file
viewer](../README.md) remains available for offline use and longer
timelines. Both use the same [Rust bindings](../../bindings/README.md),
[chart labels and tables](../charts.js), [Western wheel](../wheel.js)
and [Indian diagrams](../varga.js).

## Build and check

Build the [web module](../../bindings/README.md#browser-and-node) with
the path remappings. From the repository root with Node 24, Python
3.12, cached Cargo dependencies and an original
[DE440s](../../docs/luminaries.md#state-sources), run

```sh
export DE440S=/absolute/path/to/de440s.bsp
python -B app/reader/build.py bindings/target/reader
node app/reader/test.mjs
```

Use a clean output directory outside tracked source. Serve its contents
on one origin over HTTP or HTTPS, with JS module MIME types for both
`.js` and `.mjs`. Allow same-origin module workers and WebAssembly.
Include the generated license file. The build generates three synthetic
[Shanghai readings](../design.md) using this same WASM. It also splits
the unchanged JPL file into two transport chunks. Keep the generated
output and user downloads out of Git. Review upstream data and software
terms before distributing a build.

Without `DE440S`, the [Node tests](test.mjs) exercise civil clocks,
DST, date projection and the embedded models only. With it, also check
D1/D9, a time window, whole-sign versus equal houses and an undefined
polar house system.

## Reading a chart

- Choose 填写出生资料 for an empty record. The first screen is a labeled
  example. An exact or hypothetical time uses the supplied IANA zone
  or signed offset. The device time zone is irrelevant. For a repeated
  hour, convert all affected time labels to the same known offset.
- Choose 男命 or 女命 for automatic BaZi direction and Zi Wei ages.
  A manual direction overrides BaZi alone. Zi Wei projects the same
  instant onto fixed +08, then applies its separate rollover choice.
- Without a time, enter a confirmed +08 day for calendar conversion only.
  With a range, select one hypothetical instant in the half-open window.
  The [change search](../../docs/events.md#birth-time-windows) covers
  selected placements only. It does not establish the birth time.
- The two full natal charts require coordinates and a verified kernel.
  An invalid file or failed load leaves a visible warning and the built-in
  approximation. A failed placement does not invalidate other systems.
  Use the offline viewer for extended searches.
- The [worker](worker.js) keeps one verified handle until replacement,
  release, cancellation or page close. The site option requests the
  same two files for every date. The local file option reads browser
  bytes only. The reader has no profile database or analytics.
  Printing or saving JSON discloses the displayed birth information.
- `wanxiang.reading.v1` records the example flag, WASM digest, inputs,
  resolved times and calculation results including per-panel errors.
  Inspect `lights.ok.ephemeris` to identify the actual model. This is
  a separate format from the offline viewer's single-chart exports.
