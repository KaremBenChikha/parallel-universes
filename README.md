# Parallel universes

Change one law of a world, keep everything else the same, write down a guess, and let the engine judge it.

## The workflow

```
idea -> pu new NAME -> pu check NAME -> pu run NAME -> dashboard -> next idea
        one change,     refuses unknown   5000 paired     hypothesis, verdict,
        one guess       rules, no guess   histories       charts, playback
```

| Step | Command | Time on Citadel |
|---|---|---|
| Write a universe (you, or a Claude session: "make a universe where...") | `./pu new NAME`, then [docs/WRITER.md](docs/WRITER.md) | minutes |
| Compare with its control, judge the guess, publish | `./pu run NAME` | about 20 s for 10,000 histories |
| Let an AI play the six leaders | `./pu ask` / `./pu answer`, or `./pu lead NAME SEED` (needs `claude auth login`) | about 5 s per decade of history |
| One big world, one at a time | `./pu world planet valleys=183000` | see [docs/SIZING.md](docs/SIZING.md) |

Dashboard: https://universes.citadel.internal (internal app: Citadel's Caddy forwards to 127.0.0.1:8095, no port of its own is open).

A verdict is *right* only if the difference is clear of chance (95%) **and** at least 5% of the control. Smaller but real
differences read "too small to matter". 12 measures per run means a stray "clear" result now and then: judge the guess, not
whatever moved.

## Parts

| Folder | What |
|---|---|
| `universes/` | one text file per universe |
| `engine/` | all the code, Rust, no dependencies: the simulator (rootless Podman, no network) and the `pu` command. `./pu build` runs the tests |
| `tools/prompt.md` | the role given to Claude when it plays the leaders |
| `site/`, `service/` | dashboard, served by finance-rs in Podman (32 MB, no network, systemd user socket) |
| `minds/` | every decision an AI leader made; the history replays from it for free |
| `results/` | one JSON per run |

First time on a machine: `engine/build.sh` (needs Docker, Podman and the pinned Rust image), then `./pu service install`.
Remove the dashboard service: `./pu service remove`.

The first version was Python. It lives on the branch `python-legacy`; the Rust results were checked against it.

## The world

Six valleys, 120 founders with four traits (curious, careful, kind, bold). Recipes live in heads, are copied to children with
mistakes (3% order swap, 0.4% wrong material), and die with the last person who knows them. Every 10 years each leader picks:
explore, teach, trade, raid, write recipes down, or settle an empty valley.

**Order World.** In the control, joining matter is abelian (Z6). In Order World it is S3, the smallest non-abelian group. Both
have 6 materials and equal blind luck, so only order differs.

## Results so far (5000 pairs, 1000 years, 2026-12-24)

| Universe | Guess | Verdict | What moved |
|---|---|---|---|
| Order World | knowledge is lost more often | real but too small (+1%) | accident deaths 65.5 to 145.5 |
| Order World, no swap mistakes (check) | the accident gap disappears | right | only repairs, 0 to 3.3 |
| Forgetting World | knowledge stops lower | wrong | accident deaths 65.5 to 96.1, people +7% |
| Long Lives | fewer crafts forgotten | real but too small (-2%) | knowledge +34%, raids -32%, accident deaths 65.5 to 178.7 |
| Dry World (droughts 4 times as often) * | fewer people, more raids | people wrong, raids right | people +9%, raids +18%, soil lasts longer |
| Dry World, constant soil (check) * | fewer people | right | people -6%: recovering soil was the reason |
| Dry World, no raids (check) * | still fewer people | wrong | people +8% |
| Curious World (5 times as many experiments) * | more discoveries, more accident deaths | right, right | discoveries 37.7 to 156.2, accident deaths 64.9 to 402.7, people +31% |
| Curious World, no wrong materials (check) * | still more accident deaths | right | accident deaths 39.5 to 284.3 |

\* Real predictions: the guess was pushed (commit e5f7cb7) before the run, on seeds 10001 to 15000 that nobody had looked at.
The constant soil check came later: guess pushed in commit 4e4640b before its run, on the same seeds.
The others got their checkable guess after earlier results had been seen.

**Main result:** the more often order matters, the more people die in accidents, step by step: 64 deaths per history when it never matters, 185 when it
matters in 30 of 36 pairs, over 24 different laws ([details](docs/SENSITIVITY.md)). Guess pushed before the run.

**Do they survive other numbers?** Tested with `pu sweep` ([details](docs/SENSITIVITY.md)): Order World's accident deaths hold in all 77 variants.
Dry World's extra people hold in only 24 of 40 random worlds, so that result depends on the numbers we chose.

## Limits of the method

- Rates and rules are chosen, not measured. Results mean "if the world works like this".
- Writing is probably too weak in the model (Forgetting World does better without it). Fix before drawing conclusions on it.
- Engine v2 stores traits in 16 steps to save memory. It matches v1 on 24 averages except raids and war deaths in Order World,
  about 1 to 2% lower (z about -2.4), and v1 matched Python. Chance or rounding, not settled.
- An AI-led history is one story. It becomes evidence only when repeated many times.
