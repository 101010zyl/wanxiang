"""Check repository links and run the requests in the adapter guide."""
import json
import re
from pathlib import Path
from urllib.parse import unquote, urlsplit

from wanxiang_bindings import calculate

ROOT = Path(__file__).resolve().parents[2]


def check_links():
    count = 0
    for pattern in ("*.md", "app/**/*.md", "bindings/*.md", "docs/**/*.md"):
        for path in ROOT.glob(pattern):
            doc = path.read_text(encoding="utf-8")
            links = re.findall(r'\]\(([^)\s]+)\)', doc) + re.findall(r'^\[.*?\]:\s*(\S+)', doc, re.M)
            for target in links:
                link = urlsplit(target)
                if link.scheme or link.netloc:
                    continue
                dest = path.parent / unquote(link.path) if link.path else path
                assert dest.exists(), (path, target)
                if link.fragment and dest.suffix == ".md":
                    headings = re.findall(r'^#{1,6} (.+)$', dest.read_text(encoding="utf-8"), re.M)
                    ids = {re.sub(r'[^\w -]', '', h.lower().strip()).replace(' ', '-') for h in headings}
                    assert unquote(link.fragment) in ids, (path, target)
                count += 1
    print(count, "local Markdown links checked")


def unique_fields(pairs):
    result = dict(pairs)
    assert len(result) == len(pairs), ("duplicate JSON key", pairs)
    return result


def check_examples(kernel):
    guide = (ROOT / "bindings/README.md").read_text(encoding="utf-8")
    rows = re.findall(r'^\| `([a-z_]+)` \| (Plain|Kernel|Either) \|', guide, re.M)
    entries = dict(rows)
    source = (ROOT / "bindings/src/lib.rs").read_text(encoding="utf-8")
    enum = source.split("enum Request {", 1)[1].split("\n}", 1)[0]
    # Each variant has one payload. The actual calls below verify its wire name.
    assert len(re.findall(r"^    \w+\(", enum, re.M)) == len(entries) == len(rows)
    blocks = re.findall(r'```json\n(.*?)\n```', guide, re.S)
    samples = [json.loads(s, object_pairs_hook=unique_fields) for s in blocks]
    requests = [s for s in samples if len(s) == 1]  # exclude response fragments
    for op, base in (("true_nodes", "mean_nodes"), ("western_composite", "western_synastry"),
                     ("indian_events", "western_transits"), ("indian_transits", "western_transits"),
                     ("lahiri_events", "tropical_events")):
        requests.append({op: next(s[base] for s in samples if base in s)})
    requests.extend([{"to_lunar": "2033-12-22"}, {"terms": 2024},
                     {"to_gregorian": dict(day=1, leap=True, month=11, year=2033)}])
    assert entries.keys() == {op for req in requests for op in req}
    for request in requests:
        op, = request
        q = json.dumps(request)
        plain = json.loads(calculate(q))
        if entries[op] == "Kernel":
            assert plain == {"error": "ephemeris_required"}, (op, plain)
        else:
            assert "ok" in plain, (op, plain)
        if kernel is None:
            continue
        full = json.loads(kernel.calculate(q))
        if entries[op] == "Plain":
            assert full == {"error": "invalid_request"}, (op, full)
        else:
            assert "ok" in full, (op, full)
            if entries[op] == "Either" and op != "luminaries":
                assert full == plain, op
    print(len(entries), "operations,", len(requests), "examples including variants")
