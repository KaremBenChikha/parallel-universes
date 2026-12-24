# Tutorial: from an idea to a verdict

> **Numbers from the first round** (git tag `model-1`), before valleys that write had books. Current numbers: [PAPER.md](PAPER.md), section 5.

We follow one real universe, Order World, from the idea to the check of its cause. Every file and number below is in the project.
One run takes about 20 seconds.

**Honest note first.** Order World was explored in earlier runs. Its `predict` line was added after those results were seen.
So this page shows how the tool works. It is not an example of a true blind prediction. For your own universe, write the guess first.

## 0. The world in one minute

- Six valleys, 20 founders each. People have four traits: curious, careful, kind, bold.
- There are four crafts: food, healing, shelter, power. Each has 10 levels. Each level needs one recipe.
- A recipe is two pairs of materials: join A then B, and join C then D. There are six materials.
- Children learn recipes from adults, with mistakes: 3% chance per pair to flip the order, 0.4% to use a wrong material.
- A craft level is lost in a valley when no living adult can do it any more.
- A power recipe that no longer works can cause an accident, and people die.
- Every 10 years each leader picks one action: explore, teach, trade, raid, write recipes down, or settle an empty valley.

## 1. The idea

> What if the order of joining mattered?

In our control, joining is like adding on a clock with six hours: A then B gives the same as B then A. In Order World it is like
moving three cards around: the order can change the result. (Mathematicians say Z6 and S3.)

This is a fair change. In both worlds each result comes from exactly 6 of the 36 possible pairs, so a blind try has the same
chance to work. Only the role of order is different.

## 2. One change, one file

```
./pu new order-world
```

This creates `universes/order-world.txt`. The finished file is:

```
name = Order World
change = joining matter is not abelian
guess = knowledge is lost more often
law = ordered
predict = losses up
```

Only `law` differs from the control. Every setting you do not write keeps its normal value.

`guess` is for people. `predict` is for the engine: `measure up`, `measure down` or `measure same`, with commas between several.

| Measure | Meaning |
|---|---|
| `pop`, `peak` | people alive at the end, highest number of people |
| `valleys` | valleys with people at the end |
| `craft` | working levels per valley, summed over the four crafts (0 to 40) |
| `discoveries` | times a person found a next recipe that works |
| `losses` | times a valley lost craft levels |
| `repairs` | broken recipes fixed by flipping a pair back |
| `accidents`, `accident_deaths` | accidents, and people killed in them |
| `wars`, `war_deaths` | raids, and people killed in them |
| `scripts` | valleys that write recipes down at the end |

## 3. Check

```
./pu check order-world
```

```
ok: Order World against control (the law is a group)
```

The check fails if a setting is unknown, a value is out of range, or the guess is missing.

## 4. Run

```
./pu run order-world
```

The engine plays 5000 histories of the control and 5000 of Order World. History number 7 of both worlds has the same seed: same
founders, same target recipes. The answer (from `results/order-world.json`, 1000 years, 5000 pairs):

| Measure | Control | Order World | Difference | 95% interval ± | Change |
|---|---|---|---|---|---|
| `pop` | 156.27 | 156.80 | +0.54 | 1.47 | 0.3% |
| `craft` | 22.67 | 21.70 | -0.97 | 0.15 | -4.3% |
| **`losses`** | **49.30** | **49.87** | **+0.57** | **0.37** | **+1.2%** |
| `repairs` | 0.00 | 140.04 | +140.04 | 1.43 | from zero |
| `accidents` | 9.85 | 22.00 | +12.14 | 0.41 | +123% |
| `accident_deaths` | 65.50 | 145.50 | +80.00 | 3.24 | +122% |
| `wars` | 11.51 | 11.19 | -0.31 | 0.15 | -2.7% |

(The dashboard shows all 12 measures.)

```
guess: losses up -> too small to matter
```

## 5. Read the verdict

Our guess was `losses up`. The engine asks two questions:

1. **Is it clear of chance?** The difference is between +0.20 and +0.94. Zero is outside, so yes.
2. **Is it big enough?** 5% of 49.30 is 2.47. We have 0.57. No.

So: *too small to matter*. The guess was not confirmed. The effect exists in this model, but it is about 1%.

| Verdict | Read it as | Example from the project |
|---|---|---|
| **right** | It moved as you said, clearly, by at least 5%. For `same`: any change is surely under 5% | `accident_deaths same` in the check of step 7 |
| **too small to matter** | You had the right direction, but the change is under 5% | `losses up` in Order World |
| **wrong** | The run rules out a 5% change in your direction. It went the other way, or did not really move | `craft down` in Forgetting World: it went up by 0.33 ± 0.14 |
| **unclear** | The interval is too wide to decide. Run more pairs | none so far |

*Wrong* is a good result: you learned something. Do not edit the guess to make it right.

## 6. Something else moved

Accident deaths went from 65.50 to 145.50. Nobody wrote that in the guess. So for now it is only an observation: with 12 measures,
you must not pick the biggest one and call it a prediction.

But we can ask why. A possible cause:

- In the control, flipping a pair does nothing. A then B is B then A.
- In Order World, a flipped pair often breaks the recipe.
- A broken power recipe can cause an accident.

If this is the cause, then with no flipping mistakes the gap must disappear.

## 7. The cause-off check

Switch the suspected cause off **in both worlds**. That needs two files: a new control and a new universe.

`universes/control-no-swap.txt`

```
name = Our kind of world, perfect copyists
change = check: order mistakes switched off
guess = none
swap = 0
control = control-no-swap
```

`universes/order-world-no-swap.txt`

```
name = Order World, perfect copyists
change = check: order mistakes switched off
guess = the accident gap disappears
law = ordered
swap = 0
control = control-no-swap
predict = accident_deaths same
```

Between these two files there is still only one difference: `law`.

```
./pu run order-world-no-swap
```

| Measure | Control, no flips | Order World, no flips | Difference | 95% interval ± |
|---|---|---|---|---|
| **`accident_deaths`** | **66.04** | **65.05** | **-0.99** | **1.81** |
| `losses` | 49.43 | 49.18 | -0.25 | 0.38 |
| `craft` | 22.68 | 22.57 | -0.10 | 0.15 |
| `repairs` | 0.00 | 3.29 | +3.29 | 0.06 |

```
guess: accident_deaths same -> right
```

5% of 66.04 is 3.30. The interval goes from -2.80 to +0.82, all inside ±3.30. So the engine can say "same".

## 8. What we may say, and what we may not

- **Yes:** in this model, when order matters, flipped recipes lead to more accident deaths (65.50 to 145.50), and without flips
  the gap is gone.
- **Yes:** our guess about lost knowledge was not confirmed. The change is about 1%.
- **No:** "in a real world with such a law, more people would die". The rates are chosen, not measured.
- **Not tested:** why knowledge is not lost much more often. One idea is that people repair flipped recipes (140.04 repairs per
  history). That idea would need its own universe.

## 9. Your turn

1. Say your idea in one sentence, with one change.
2. `./pu new NAME`, then edit the file. Settings and ranges: `docs/WRITER.md`.
3. Write `guess` and `predict`. Do it before any run, also before a small one.
4. `./pu check NAME`, `./pu run NAME`.
5. Read the verdict of your guess first, then the other measures.
6. Write the cause-off check. Run it.
7. Write down what the model may be getting wrong.

A ready template and five worked plans are in [TEST-PLAN.md](TEST-PLAN.md).
