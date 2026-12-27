"""Build the private trial from the same bindings and renderers as the offline viewer."""
import argparse
import hashlib
from html import unescape
import os
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from build import WEB, notices

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
args = parser.parse_args()
out = args.output.resolve()
out.mkdir(exist_ok=True, parents=True)
kernel = Path(os.environ["DE440S"]).resolve()
raw = kernel.read_bytes()
if hashlib.sha256(raw).hexdigest() != "c1c7feeab882263fc493a9d5a5b2ddd71b54826cdf65d8d17a76126b260a49f2":
    raise ValueError("DE440S must be the unmodified JPL file")
wasm = WEB / "wanxiang_bindings_bg.wasm"
loader = WEB / "wanxiang_bindings.js"
examples = subprocess.check_output(
    ["node", HERE / "examples.mjs", loader, wasm, kernel], text=True)
for file in (wasm, loader, HERE / "worker.js", HERE / "compute.mjs", HERE / "index.html", HERE / "reader.css"):
    shutil.copyfile(file, out / file.name)
mid = len(raw)//2
for i, part in enumerate([raw[:mid], raw[mid:]]):
    (out / f"de440s-{i}.bin").write_bytes(part)
sources = [HERE.parent / file for file in ("charts.js", "wheel.js", "varga.js")] + [HERE / "reader.js"]
js = "\n".join(path.read_text(encoding="utf-8") for path in sources)
digest = hashlib.sha256(wasm.read_bytes()).hexdigest()
(out / "reader.js").write_text(f'const wasmDigest="{digest}";\nconst samples={examples};\n' + js, encoding="utf-8")
(out / "licenses.txt").write_text(unescape(notices()), encoding="utf-8")
