# Parallel universes

> **Numbers from the first round** (git tag `model-1`), before valleys that write had books. Current numbers: [PAPER.md](PAPER.md), section 5.

Change one law of a small simulated world, write down a guess, and let the engine judge the guess.

Status: draft of 2026-12-24. Private: nothing here is published without Karem's go.

## What it does

A Rust program simulates six valleys of people over 1000 years. They discover recipes, teach them to children with copying
mistakes, trade, raid and forget. A *universe* is one text file that changes exactly one law of that world and carries a guess.
The tool runs 5000 histories of the normal world (the control) and 5000 of the changed world with the same seeds, then says if
the guess was right. A second universe switches the suspected cause off, to check the explanation.

![The parts](system.svg)

## One real result

**Order World**: the order in which two materials are joined now matters (salt then iron is not always iron then salt).

| Measure, mean per history | Control | Order World | Difference (95%) | |
|---|---|---|---|---|
| Crafts forgotten (`losses`) | 49.30 | 49.87 | +0.57 ± 0.37 | the guess: real, but only about 1%, too small to matter |
| Accident deaths | 65.50 | 145.50 | +80.00 ± 3.24 | not the guess, noticed after the run |

The check: when people copy recipes without order mistakes, accident deaths are 66.04 and 65.05, and the gap is gone.
Numbers: `results/order-world.json` and `results/order-world-no-swap.json`. Step by step: [TUTORIAL.md](TUTORIAL.md).

## Quick start

First time on a machine (needs Docker, Podman and the pinned Rust image):

```
engine/build.sh
./pu service install
```

Then:

```
./pu new my-idea          # creates universes/my-idea.txt, edit it
./pu check my-idea        # valid? has a guess?
./pu run my-idea          # 10,000 histories, about 20 s
```

Open the internal dashboard to see the verdict. `./pu help` lists every command.

## The workflow

![The process](process.svg)

1. One idea, one changed setting. The settings are listed in `docs/WRITER.md`.
2. Write `guess` (words) and `predict` (checkable, for example `losses up`) before the run. Never edit them after.
3. Run it, read the verdict.
4. If something moved, write a second universe with the suspected cause switched off.

If the idea needs a rule the engine does not have, the engine refuses the file. That is engine work, not a text file.

## How a verdict is reached

For each of 12 measures the engine takes the difference inside each pair of histories, the mean, and its 95% interval.
"Big enough" means at least 5% of the control.

| Verdict | For a guess of `up` or `down` | For a guess of `same` |
|---|---|---|
| right | clear of zero, on the guessed side, big enough | the whole interval is inside ±5% |
| too small to matter | clear of zero, on the guessed side, under 5% | not used |
| wrong | the interval rules out a 5% change in the guessed direction | clear of zero, and not inside ±5% |
| unclear | none of these: run more pairs | none of these: run more pairs |

## Folders

| Folder | What |
|---|---|
| `universes/` | input: one text file per universe |
| `engine/` | all the Rust code: the simulator and the `pu` command, no outside libraries |
| `results/` | output: one JSON per run |
| `minds/` | the decisions of AI leaders, so a history can be replayed without calling the AI again |
| `site/`, `service/` | the internal dashboard and its user service |
| `tools/prompt.md` | the role given to Claude when it plays the leaders |
| `docs/` | writer guide, sizing, universe catalogue |

The first version was in Python. It is kept on the branch `python-legacy`, and the Rust results were checked against it.

## Limits

- The rules and rates are chosen, not measured. A result says something about this model, never about the real world.
- Order World, Forgetting World and Long Lives got their `predict` line after earlier results had been seen.
  Their verdicts are not true predictions.
- With 12 measures per run, one can look clear by luck. Judge the guess, not whatever moved.
- Writing is probably too weak in the model, so say nothing about writing yet.
- One history led by an AI is a story, not evidence.
