"""Do the numbers on docs/index.html match results/? Run from the repository: python3 docs/check.py"""
import json, pathlib, re
root = pathlib.Path(__file__).resolve().parent.parent
page = (root / "docs/index.html").read_text()
load = lambda f: json.loads((root / "results" / f).read_text())
steps = {True: {}, False: {}}
rows = load("sweeps/order-steps.json")["rows"][1:]
for label, control, deaths, *_ in rows:
    steps[not label.startswith("swap = 0")].setdefault(int(re.search(r"\((\d+) of 36", label)[1]), []).append(deaths)
data = {"swap": sorted(steps[True].items()), "noswap": sorted(steps[False].items())}
want = json.dumps(data, separators=(",", ":"))
if __name__ == "__main__":
    assert f"const DATA = {want};" in page, "chart data differs, it should be: " + want
    assert f"CONTROL = {rows[0][1]:.1f}," in page
    m = {x[0]: x for x in load("order-world.json")["metrics"]}
    for k in ("accident_deaths", "losses"):
        assert f"<td>{m[k][1]:.1f}</td><td>{m[k][2]:.1f}</td>" in page, k
    sweep = load("sweeps/order-world.json")["rows"]
    assert len(sweep) == 77 and all(r[5] == "right" for r in sweep) and "all 77 versions" in page
    print("page and results agree")
