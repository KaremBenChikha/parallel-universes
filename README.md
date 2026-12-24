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
mistakes (3% order swap, 0.4% wrong material), and die with the last person who knows them, unless the valley writes and has a book. Every 10 years each leader picks:
explore, teach, trade, raid, write recipes down, or settle an empty valley.

**Order World.** In the control, joining matter is abelian (Z6). In Order World it is S3, the smallest non-abelian group. Both
have 6 materials and equal blind luck, so only order differs.

## Results so far (5000 pairs, 1000 years, 2026-12-24)

Second round: valleys that write now have books. Every guess was pushed (commit 9b070e4) before the runs, on fresh seeds. The first round is in git tag `model-1`.

| Universe | Guess | Verdict | What moved |
|---|---|---|---|
| Order World | more accident deaths; more lost crafts | right; real but too small (+1.7%) | accident deaths 73.2 to 164.1 |
| Order World, no swap mistakes (check) | the accident gap disappears | right | only repairs, 0 to 3.5 |
| Forgetting World (no writing) | knowledge stops lower | right | knowledge 24.7 to 23.0, lost crafts 43.0 to 50.4, accident deaths 73.2 to 95.8, people +3.7% |
| Long Lives | more knowledge, fewer lost crafts | right, right | knowledge 24.7 to 34.5, lost crafts 43.0 to 37.2, accident deaths 73.2 to 212.6 |
| Dry World (droughts 4 times as often) | more people | right | people +8.3%, raids +20.7% |
| Dry World, no raids (check) | not raids: still more people | right | people +7.6% |
| Dry World, constant soil (check) | fewer people | right | people -7.4%: recovering soil is the reason |
| Curious World (5 times as many experiments) | more discoveries, more accident deaths | right, right | discoveries 38.2 to 142.4, accident deaths 73.2 to 373.9 |
| Curious World, no wrong materials (check) | still more accident deaths | right | accident deaths 44.0 to 244.9 |

**Main result:** the more often order matters, the more people die in accidents, step by step: 73 deaths per history in the control, where it never matters, 211 when it
matters in 30 of 36 pairs, over 24 different laws ([details](docs/SENSITIVITY.md)).

**Do they survive other numbers?** Tested with `pu sweep` ([details](docs/SENSITIVITY.md)): Order World's accident deaths hold in all 77 variants.
Dry World's extra people hold in only 22 of 40 random worlds, so that result depends on the numbers we chose.

## Limits of the method

- Rates and rules are chosen, not measured. Results mean "if the world works like this".
- Books were added because writing did not help before. That writing helps now is a check of the new rule, not a discovery.
- Engine v2 stores traits in 16 steps to save memory. It matches v1 on 24 averages except raids and war deaths in Order World,
  about 1 to 2% lower (z about -2.4), and v1 matched Python. Chance or rounding, not settled.
- An AI-led history is one story. It becomes evidence only when repeated many times.
