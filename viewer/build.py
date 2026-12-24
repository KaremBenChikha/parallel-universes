"""Make viewer/data.js (seeds 1-5, both laws) from the simulator. Run from the project root: python3 -m viewer.build"""
import json
from universe.physics import LAWS, MATERIALS
from universe.sim import Universe

POL = ["explore", "teach", "trade", "raid", "script", "settle"]
runs = {}
for seed in range(1, 6):
    for law in LAWS:
        u = Universe(law, seed)
        s = u.run(1000)
        for f in u.frames:
            for v in f[1]:
                v[7] = POL.index(v[7])
        runs[f"{seed}/{law}"] = dict(s=s, f=u.frames, e=[[e["y"], e["k"], e["v"], e["t"], e["w"]] for e in u.events])
with open("viewer/data.js", "w") as f:
    f.write("window.DATA=" + json.dumps(dict(pol=POL, mats=MATERIALS, laws=LAWS, runs=runs), separators=(",", ":")) + ";\n")
