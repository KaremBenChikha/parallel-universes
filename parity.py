"""Fresh Python seeds against Rust `engine stats` output: python3 parity.py RUST_STATS_FILE LAW FIRST N WORKERS"""
import statistics as st, sys
from concurrent.futures import ProcessPoolExecutor
from run import one, KEYS

if __name__ == "__main__":
    f, law, first, n, w = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:])
    with ProcessPoolExecutor(w) as ex:
        rows = list(ex.map(one, [(law, s, {}) for s in range(first, first + n)], chunksize=10))
    rust = {k: (float(m), float(c)) for k, m, c in (l.split() for l in open(f))}
    for k in KEYS:
        x = [r[k] for r in rows]
        m, c = rust[k]
        se = (st.variance(x) / n + (c / 1.96) ** 2) ** .5
        print(f"{k:16}{st.mean(x):9.2f}{m:9.2f}  z={(m - st.mean(x)) / se if se else 0:.1f}")
