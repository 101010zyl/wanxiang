import { initSync, load_de440s } from "@wanxiang";

let kernel;
async function search({module, file, requests}) {
  if (!kernel) {
    initSync({module});
    const bytes = await file.arrayBuffer().catch(() => null);
    if (!bytes) return postMessage({error:"unreadable"});
    kernel = load_de440s(new Uint8Array(bytes));
    if (!kernel) return postMessage({error:"invalid_ephemeris"});
  }
  const results = [];
  for (const request of requests) {
    const {ok,error} = JSON.parse(kernel.calculate(JSON.stringify(request)));
    if (error) return postMessage({error});
    results.push(ok);
    if (requests.length > 1) postMessage({completed:results.length});
  }
  postMessage({results});
}

self.onmessage = ({data}) => search(data).catch(() => postMessage({error:"worker"}));
