"""python3 run.py play  -> runs/seed1.json for the viewer.   python3 run.py compare [seeds] -> runs/compare.json"""
import json, statistics as st, sys, time
from concurrent.futures import ProcessPoolExecutor
from universe.sim import Universe

YEARS = 1000
KEYS = ("pop", "peak", "valleys", "craft", "discoveries", "losses", "repairs", "accidents", "accident_deaths",
        "wars", "war_deaths", "scripts")


def one(job):
    law, seed, over = job
    return Universe(law, seed, **over).run(YEARS)


def play(seed):
    out = {}
    for law in ("abelian", "ordered"):
        t = time.time()
        u = Universe(law, seed)
        s = u.run(YEARS)
        out[law] = dict(summary=s, frames=u.frames, events=u.events)
        print(law, round(time.time() - t, 1), "s", s)
    json.dump(out, open(f"runs/seed{seed}.json", "w"), separators=(",", ":"))


def compare(n, workers):
    res = {}
    arms = {"main": {}, "no_swap_errors": {"swap": 0.0}}
    with ProcessPoolExecutor(workers) as ex:
        for arm, over in arms.items():
            for law in ("abelian", "ordered"):
                res[f"{arm}/{law}"] = list(ex.map(one, [(law, s, over) for s in range(1, n + 1)]))
    for arm in arms:
        A, B = res[f"{arm}/abelian"], res[f"{arm}/ordered"]
        print(f"\n{arm}  (n={n} paired seeds)  abelian | ordered | mean diff +- 95%")
        for k in KEYS:
            d = [b[k] - a[k] for a, b in zip(A, B)]
            ci = 1.96 * st.stdev(d) / n ** .5
            print(f"{k:16}{st.mean(a[k] for a in A):9.1f}{st.mean(b[k] for b in B):9.1f}"
                  f"{st.mean(d):9.1f} +- {ci:.1f}{'  *' if abs(st.mean(d)) > ci else ''}")
        for name, R in (("abelian", A), ("ordered", B)):
            sy = [x["script_year"] for x in R if x["script_year"]]
            print(name, "extinct:", sum(x["extinct"] is not None for x in R), "| first script, median year:",
                  st.median(sy) if sy else None)
    json.dump(res, open("runs/compare.json", "w"))


if __name__ == "__main__":
    if sys.argv[1] == "play":
        play(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
    else:
        compare(int(sys.argv[2]) if len(sys.argv) > 2 else 40, int(sys.argv[3]) if len(sys.argv) > 3 else 4)
