"""results/*.json -> site/data/. Keeps the dashboard under the web server's 2 MB limit and says so if it cannot."""
import json, os, pathlib, sys

root = pathlib.Path(__file__).resolve().parent.parent
out = root / "site" / "data"
out.mkdir(parents=True, exist_ok=True)
index, keep = [], {"index.json"}
for p in sorted((root / "results").glob("*.json")):
    d = json.loads(p.read_text())
    kind = d.get("kind", "report")
    d["file"] = p.stem
    if kind == "played":
        d["history"]["e"] = [e for e in d["history"]["e"] if e[1] != "repair"]
    row = {k: d[k] for k in ("file", "name", "change", "guess", "made", "years") if k in d}
    row["kind"] = kind
    if kind == "report":
        row.update(pairs=d["pairs"], predict=d["predict"], control=d["control"])
        row["top"] = sorted((m for m in d["metrics"] if abs(m[3]) > m[4] and m[1] and abs(m[3]) >= .05 * m[1] and m[0] not in ("repairs", "scripts")),
                            key=lambda m: -abs(m[3] / m[1]))[:1]
    else:
        row["people"] = d["metrics"][1][1]
        row.update({k: d[k] for k in ("seconds", "mb") if k in d})
    index.append(row)
    keep.add(p.stem + ".json")
    t = out / (p.stem + ".tmp")
    t.write_text(json.dumps(d, separators=(",", ":"), ensure_ascii=False))
    os.replace(t, out / (p.stem + ".json"))
(out / "index.tmp").write_text(json.dumps(index, separators=(",", ":"), ensure_ascii=False))
os.replace(out / "index.tmp", out / "index.json")
stale = [f for f in out.iterdir() if f.name not in keep]
size = sum(f.stat().st_size for f in (root / "site").rglob("*") if f.is_file())
print(f"dashboard: {len(index)} results, {size / 1e6:.2f} of 2.09 MB" + (f", not in results: {[f.name for f in stale]}" if stale else ""))
if size > 2 * 1024 * 1024:
    sys.exit("too big: the web server will keep showing the previous version")
