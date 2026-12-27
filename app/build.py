"""Bundle the local chart viewer after building the web bindings."""
from base64 import b64encode
from hashlib import sha256
from html import escape
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
WEB = HERE.parent / "bindings/target/web"


def payload(name):
    return b64encode((WEB / name).read_bytes()).decode("ascii")


def notices():
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
         "--filter-platform", "wasm32-unknown-unknown"],
        cwd=HERE.parent / "bindings",
    )
    # Read the locked dependencies' notices locally. Group identical texts.
    texts = {}
    for package in json.loads(metadata)["packages"]:
        name = package["name"]
        directory = Path(package["manifest_path"]).parent
        if name == "sofars":
            notice = (HERE.parent / "bindings/NOTICE-SOFARS.txt").read_text(encoding="utf-8")
            if not notice.endswith((directory / "LICENSE").read_text(encoding="utf-8")):
                raise ValueError("Astronomy notice does not match the locked license")
            texts.setdefault(notice, []).append(f"{name} {package['version']}")
            continue
        if name == "wanxiang-bindings":
            directory = HERE.parent
        primary = ("LICENSE-MIT", "LICENSE.MIT", "LICENSE.txt", "LICENSE.md")
        if name == "generic-array":
            primary = ("LICENSE",)
        for patterns in (primary,
                         ("LICENSE-UNICODE",), ("NOTICE", "NOTICE.txt")):
            notice = next((directory / f for f in patterns if (directory / f).is_file()), None)
            if notice:
                text = notice.read_text(encoding="utf-8").strip()
                texts.setdefault(text, []).append(f"{name} {package['version']}")
            elif patterns == primary:
                raise ValueError(f"Review the license of {name}")
    return escape("\n\n".join(", ".join(sorted(names)) + "\n\n" + text
                              for text, names in sorted(texts.items())))


def build():
    html = (HERE / "index.html").read_text(encoding="utf-8")
    js = "\n".join((HERE / name).read_text(encoding="utf-8")
                   for name in ("charts.js", "app.js", "natal.js", "wheel.js", "varga.js",
                                "timeline.js", "periods.js"))
    loader = "data:text/javascript;base64," + payload("wanxiang_bindings.js")
    worker = (HERE / "worker.js").read_text(encoding="utf-8").replace("@wanxiang", loader)
    js = js.replace("@wanxiang", loader).replace("@worker", "data:text/javascript;base64," + b64encode(worker.encode()).decode("ascii"))
    wasm = (WEB / "wanxiang_bindings_bg.wasm").read_bytes()
    js = js.replace("@module", b64encode(wasm).decode("ascii")).replace("@digest", sha256(wasm).hexdigest())
    html = html.replace("/* styles */", (HERE / "app.css").read_text(encoding="utf-8"))
    html = html.replace("/* viewer */", js).replace("<!-- notices -->", notices())
    out = WEB.parent / "Wanxiang.html"
    out.write_text(html, encoding="utf-8")
    return out


if __name__ == "__main__":
    print(build())
