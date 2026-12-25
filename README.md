# Parallel universes

Change one law of a simulated world, keep everything else the same, write down a guess, and let the program judge it.

**Main result:** [When the order of steps matters, copying mistakes kill more](docs/order-of-steps.pdf) (5 pages, not peer reviewed).
In a world where the order of steps matters, the same rate of copying mistakes kills more than twice as many people in accidents (73 to 164 per 1000-year history),
while the stock of knowledge hardly changes. The model is a toy: this says nothing direct about real societies.

## What is here

| Folder | What |
|---|---|
| `docs/order-of-steps.pdf`, `paper/` | the paper and its source; `paper/auto/` is written by `./pu paper` from `results/` |
| [docs/MODEL.md](docs/MODEL.md) | the full model, detailed enough to rebuild it |
| [docs/SENSITIVITY.md](docs/SENSITIVITY.md) | which results survive when the chosen numbers change |
| [docs/TUTORIAL.md](docs/TUTORIAL.md) | **start here**: test your own "what if", step by step |
| [docs/WRITER.md](docs/WRITER.md) | all the settings you can change |
| [docs/UNIVERSES.md](docs/UNIVERSES.md), [docs/NOTES.md](docs/NOTES.md) | working notes: every universe, wrong guesses included, and the literature search |
| `universes/` | one text file per universe, `.sweep` files are test plans |
| `results/` | one JSON file per run |
| `engine/` | all the code, in Rust, without outside libraries |
| `replication/` | a second program in C, written from MODEL.md alone, and its output |
| `site/`, `service/` | a small local dashboard and the way I host it |
| `minds/`, `tools/prompt.md` | an experiment with an AI playing the leaders; not used in the paper |

## Try it

You need Linux with rootless Podman and a user id of 1000. The build runs the tests.

```
podman pull docker.io/library/rust@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d
engine/build.sh
./pu run order-world          # 5000 pairs of histories, about 20 s on 4 free cores
./pu help
```

A seed always gives the same history, so your numbers should match `results/order-world.json` exactly.

Your own question:

```
./pu new my-idea              # creates universes/my-idea.txt: change one setting, write your guess
git add universes/my-idea.txt && git commit -m "My guess"   # so the result can record that the guess came first
./pu run my-idea
```

Step by step, with a real example: [docs/TUTORIAL.md](docs/TUTORIAL.md).

To see the dashboard: `./pu site`, then `python3 -m http.server -d site`.

The paper is built with `tectonic paper/main.tex`.

## How a guess is judged

Each run compares 5000 pairs of histories that start from the same seed. A guess is *right* only if the difference is clear of chance (95%) and at least 5% of the control.
A real but smaller difference is *too small to matter*. When something moves, a second universe switches the suspected cause off.

## Results so far

5000 pairs, 1000 years. Every guess was committed (9b070e4) before the runs, on fresh seeds. An exploratory first round, with an earlier model, is in git tag `model-1`; it had already shown the direction of these effects.

| Universe | Guess | Verdict | What moved |
|---|---|---|---|
| Order World | more accident deaths; more lost knowledge | right; too small to matter (+1.7%) | accident deaths 73.2 to 164.1 |
| Order World, no swap mistakes (check) | the accident gap disappears | right | only repairs, 0 to 3.5 |
| Forgetting World (no writing) | knowledge stops lower | right | knowledge 24.7 to 23.0 |
| Long Lives | more knowledge, fewer losses | right, right | knowledge 24.7 to 34.5, losses 43.0 to 37.2 |
| Dry World (droughts 4 times as often) | more people | right | people +8.3% |
| Dry World, constant soil (check) | fewer people | right | people -7.4%: recovering soil is the reason |
| Curious World (5 times as many experiments) | more discoveries, more accident deaths | right, right | discoveries 38.2 to 142.4, accident deaths 73.2 to 373.9 |

Order World holds in all 77 variants of the chosen numbers. Dry World holds in only 50 of 77, so it depends on numbers we chose.

## Limits

- Rates and rules are chosen, not measured. Results mean "if the world works like this".
- Order World needs a society that can build up knowledge. When children copy a random adult and there are no books, the effect is gone ([test](docs/SENSITIVITY.md)).
- The code, the runs and the texts were made with Claude, an AI model by Anthropic, under my direction. The C program was written by the same AI family. No independent person has repeated the work yet.
- The first version was in Python (branch `python-legacy`).

If you repeat it or find a mistake, please open an issue.

## License

[MIT](LICENSE)
