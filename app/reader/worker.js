import init, {calculate,load_de440s} from "./wanxiang_bindings.js";
import {resolve,charts} from "./compute.mjs";

let ready, kernel, source;
async function fetchBytes(url) {
  const response = await fetch(url,{cache:"no-store"});
  if (!response.ok) throw Error("asset");
  return new Uint8Array(await response.arrayBuffer());
}

async function load(file) {
  if (file) {
    if (file.size !== 32726016) return;
    return load_de440s(new Uint8Array(await file.arrayBuffer()));
  }
  const buffer = new Uint8Array(32726016);
  for (let n=0; n<2; ++n) {
    const piece = await fetchBytes(`./de440s-${n}.bin`);
    if (piece.length !== buffer.length/2) return;
    buffer.set(piece,n*piece.length);
  }
  return load_de440s(buffer);
}

self.onmessage = async ({data:{input,file}}) => {
  try {
    ready ??= init({module_or_path:await fetchBytes("./wanxiang_bindings_bg.wasm")});
    await ready;
    const plain = q => JSON.parse(calculate(JSON.stringify(q)));
    const resolved = resolve(input,plain);
    if (resolved.error) return postMessage({error:resolved.error,endpoint:resolved.endpoint});
    const need = !input.unknown && input.model !== "builtin";
    let warning;
    if (need && !kernel) {
      postMessage({loading:true});
      try {
        kernel = await load(file);
        if (kernel) source = input.model;
        else warning = "invalid_ephemeris";
      } catch {
        warning = file ? "unreadable" : "network";
      }
    }
    const full = need && kernel ? q => JSON.parse(kernel.calculate(JSON.stringify(q))) : null;
    postMessage({report:charts(input,resolved,plain,full),source,warning});
  } catch {
    postMessage({error:"worker"});
  }
};
