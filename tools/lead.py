"""Play a whole history with Claude, resumable: python3 tools/lead.py NAME SEED [--model haiku] [--max-calls 100]

Uses the `claude` command line, so it needs `claude auth login` once on this machine (subscription) or an API key later.
Every answer is kept in minds/NAME.SEED.tsv. Stop any time, run again to continue."""
import argparse, json, os, pathlib, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


def clean(year, text, valleys):
    """Model text -> one safe answer line. Raises ValueError when a valley is missing."""
    line = next((l for l in text.splitlines() if "=" in l), "").replace("\\t", "\t")
    got = {}
    for part in line.split("\t"):
        if "=" in part and ":" in part:
            v, rest = part.split("=", 1)
            act, why = rest.split(":", 1)
            got[v.strip()] = f"{act.strip().lower()}: {' '.join(why.split())[:200]}"
    missing = [v for v in valleys if v not in got]
    if missing:
        raise ValueError(f"no decision for {missing}")
    return "\t".join([str(year)] + [f"{v}={got[v]}" for v in valleys])


def think(ask, model):
    exe = shutil.which("claude") or os.environ.get("CLAUDE_CODE_EXECPATH") or sys.exit("claude command not found")
    with tempfile.TemporaryDirectory() as empty:
        r = subprocess.run([exe, "-p", "--model", model, "--tools", "", "--setting-sources", "", "--strict-mcp-config", "--disable-slash-commands",
                            "--no-session-persistence", "--output-format", "json", "--system-prompt", (ROOT / "tools/prompt.md").read_text()],
                           input=json.dumps(ask), capture_output=True, text=True, cwd=empty, timeout=180)
    d = json.loads(r.stdout or "{}")
    if d.get("is_error") or "result" not in d:
        sys.exit("Claude did not answer: " + str(d.get("result") or r.stderr)[:300])
    return d["result"]


def main():
    p = argparse.ArgumentParser()
    p.add_argument("name"), p.add_argument("seed", type=int)
    p.add_argument("--model", default="haiku"), p.add_argument("--max-calls", type=int, default=100)
    a = p.parse_args()
    pu = lambda *x: subprocess.run([ROOT / "pu", *map(str, x)], capture_output=True, text=True, check=True).stdout
    out = pu("ask", a.name, a.seed)
    calls = 0
    while out.startswith('{"ask"'):
        ask = json.loads(out.splitlines()[0])["ask"]
        names = [v["valley"] for v in ask["valleys"]]
        for attempt in range(3):
            if calls >= a.max_calls:
                sys.exit(f"stopped at year {ask['year']} after {calls} calls; run again to continue")
            calls += 1
            try:
                line = clean(ask["year"], think(ask, a.model), names)
                break
            except ValueError as e:
                print("asking again:", e)
        else:
            sys.exit("three unusable answers, stopped")
        print(line, flush=True)
        out = pu("answer", a.name, a.seed, line)
    print("finished after", calls, "calls")


if __name__ == "__main__":
    main()
