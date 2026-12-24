# Test plan: how to test a what-if and report it

> **Numbers from the first round** (git tag `model-1`), before valleys that write had books. Current numbers: [PAPER.md](PAPER.md), section 5.

Status: **plans 2 and 3 were run on 2026-12-24** with their checks, guesses pushed first (commit e5f7cb7), seeds 10001 to 15000.
Results: `docs/UNIVERSES.md`. **Plans 1, 4 and 5 have not been run.**

## Rules for every what-if

1. **One change** between the universe and its control. For a check, switch the cause off in both.
2. **Guess before any run**, also before a small trial run. Commit the file before the run, so the date is proven.
3. **The verdict is about the `predict` line only.** Everything else that moved is "noticed", not "found".
4. **Some results are automatic.** With `war = off`, wars are zero. That is the switch working, not a discovery.
5. **Report every run**, also *wrong*, *unclear* and *too small to matter*.
6. **5000 pairs** as a standard. If the verdict is *unclear*, run more pairs and say so.

A noticed effect should be confirmed on new seeds: set `first_seed` in the universe file.

## Template

```
## NAME
Status: plan | run on DATE
Idea:            one sentence
Change:          setting = value (normal value, allowed range)
Control:         file name
Guess:           in words
predict =        measure up|down|same, ...
Automatic:       what must happen because of the switch itself
Suspected cause: why we think it will move
Cause-off check: files, change, its own predict line
Wrong if:        what result would kill the guess, and what would kill the cause
Model risk:      what the model may be getting wrong

Result (after the run)
| Measure | Control | Universe | Difference | 95% +- | Change % | Verdict |
Noticed, not predicted:
What we may say in this model:
What we may not say:
```

## What "wrong" means in numbers

An `up` or `down` guess is wrong when the 95% interval rules out a 5% change in the guessed direction. A `same` guess is wrong when
the difference is clear of zero and its interval is not inside ±5%. For the normal control (`results/order-world.json`), 5% is:

| Measure | Control mean | 5% of it |
|---|---|---|
| `pop` | 156.27 | 7.81 |
| `craft` | 22.67 | 1.13 |
| `discoveries` | 37.82 | 1.89 |
| `losses` | 49.30 | 2.47 |
| `accident_deaths` | 65.50 | 3.28 |
| `wars` | 11.51 | 0.58 |

## Overview

| # | What if | Change | Normal, range | Can run today? |
|---|---|---|---|---|
| 1 | War is impossible | `war = off` | on, on or off | yes. The clean check needs a new setting |
| 2 | Droughts 4 times as often | `drought = 0.1` | 0.025, 0 to 1 | yes, check too |
| 3 | People experiment 5 times as much | `experiment = 0.05` | 0.01, 0 to 0.15 | yes, check too |
| 4 | No religion | new shared-belief rule | does not exist | no, engine work first |
| 5 | Nobody can lie about what they know | new teaching rule | does not exist | no, engine work first |

Normal values and ranges were read in `engine/src/spec.rs`.

---

## 1. War is impossible (not run yet)

- **Change:** `war = off`. Control: `control`.
- **Guess:** more people, knowledge barely changes.

```
name = No War
change = nobody can raid another valley
guess = more people, knowledge barely changes
war = off
predict = pop up, craft same
```

- **Automatic:** `wars` and `war_deaths` become 0. Do not report them as results.
- **Suspected cause:** fewer people are killed. But there is a second possible cause: a leader who cannot raid does something else
  that year (explores, teaches, trades). The run alone cannot tell the two apart.
- **Cause-off check, clean version (needs a new setting):** `raid_harm = off`, where a raid is chosen but kills nobody, takes no food
  and burns no soil. Use it in both worlds, then compare `war = on` with `war = off`. `predict = pop same`. If people still go up, the
  freed decisions are the cause, not the deaths.
- **Weaker check that runs today:** `council = 100` in both worlds (normal 10, range 1 to 1000). Leaders decide ten times less often,
  so there are far fewer raids. Files `control-rare-council` (`council = 100`) and `no-war-rare-council` (`council = 100`,
  `war = off`, `control = control-rare-council`), `predict = pop same`. It is weak because it also makes every other decision rarer,
  and a few raids remain.
- **Wrong if:** the interval of `pop` stays below +7.81, or `craft` moves clearly and its interval leaves ±1.13.
- **Model risk:** people are limited by food. The places of the dead may fill up again fast, and then `pop` barely moves.

## 2. Droughts 4 times as often (run: `pop down` wrong, `wars up` right, check wrong)

- **Change:** `drought = 0.1`: one dry year in ten on average, not one in forty. Control: `control`.
- **Guess:** fewer people, more raids.

```
name = Dry World
change = droughts come four times as often
guess = fewer people, more raids
drought = 0.1
predict = pop down, wars up
```

- **Automatic:** a dry year cuts food in all valleys at once (food x 0.6). Some loss of people is almost built in. The raids are the
  real question.
- **Suspected cause:** hunger. Hungry leaders prefer raids in the rules. There are then two ways to lose people: hunger and raids.
- **Cause-off check:** are raids the reason for fewer people? Switch war off in both. Files `control-no-war` (`war = off`,
  `control = control-no-war`) and `dry-world-no-war` (`war = off`, `drought = 0.1`, `control = control-no-war`),
  `predict = pop down`. If *right*, hunger alone is enough. If the gap goes away, raids were the cause.
- **Wrong if:** the interval of `pop` stays above -7.81, or the interval of `wars` stays below +0.58.
- **Model risk:** leaders decide only every 10 years and look at the hunger of that year. A drought between two decisions does not
  push them directly, so `wars` may move less than expected.

## 3. People experiment 5 times as much (run: both right, check right)

- **Change:** `experiment = 0.05`. Control: `control`.
- **Guess:** more discoveries, more accident deaths.

```
name = Curious World
change = people try new recipes five times as often
guess = more discoveries, more accident deaths
experiment = 0.05
predict = discoveries up, accident_deaths up
```

- **Automatic:** more tries give more finds, until crafts reach level 10. The size matters more than the direction here.
- **Suspected cause:** failed power experiments kill. The rival cause: more knowledge means more power recipes to copy, so more
  badly copied ones, and those kill too.
- **Cause-off check:** switch the rival off. In the normal law, flipping an order does no harm, so only wrong materials break a
  recipe. Set `substitute = 0` in both (normal 0.004, range 0 to 1). Files `control-true-copies` (`substitute = 0`,
  `control = control-true-copies`) and `curious-world-true-copies` (`substitute = 0`, `experiment = 0.05`,
  `control = control-true-copies`), `predict = accident_deaths up`. If *right*, the experiments themselves kill. If the gap goes away,
  the cause was bad copies.
- **Wrong if:** the interval of `discoveries` stays below +1.89, or the interval of `accident_deaths` stays below +3.28.
- **Model risk:** accidents happen only from power level 3 up, and the 4% accident chance of a failed try is chosen, not measured.

## 4. No religion (not run yet, cannot run today)

- **Problem:** the engine has no belief at all, so today's control is already a world without religion. It refuses
  `religion = off`, and a test checks that it does.
- **Engine work first (a proposal):**
  - A setting `belief = on | off`.
  - With `on`, each valley has a shared belief. It can spread to a neighbour by trade or by settling, and it can split.
  - Belief changes only two things: how much a leader trusts a neighbour when choosing to trade or raid, and nothing about recipes.
  - A new measure for shared knowledge (recipes passed by trade), because none of the 12 measures counts it.
  - Its own tests, and a new control `control-belief` with `belief = on`.
- **Change:** `belief = off`. Control: `control-belief`.
- **Guess:** fewer wars, less knowledge shared.

```
name = No Gods
change = no shared belief can form
guess = fewer wars, less knowledge shared
control = control-belief
belief = off
predict = wars down, craft down
```

`craft` is only a stand-in for "knowledge shared" until the new measure exists. The key `belief` is not valid today.

- **Automatic, and dangerous here:** if the rule says "other belief, more raids", then "no belief, fewer raids" is written into the
  code. Test several strengths of the rule, zero included, and report them all.
- **Suspected cause:** leaders raid valleys with another belief, and trade more inside the same belief.
- **Cause-off check:** beliefs exist in both worlds but leaders ignore them when they choose a raid (a setting such as
  `belief_raid = 0`). `predict = wars same`.
- **Wrong if:** the interval of `wars` stays above -5% of the new control, or the interval of `craft` stays above -5%.
- **Model risk:** very high. This tests our small rule about belief. It says nothing about any real religion. Do not ask an AI leader to
  "imagine no religion": it has read our history.

## 5. Nobody can lie about what they know (not run yet, cannot run today)

- **Problem:** in the engine nobody lies. A child sees the true level of each teacher, and a trader finds the true expert. Today's
  control is already a world without lies.
- **Engine work first (a proposal):**
  - A setting `lies = on | off`.
  - With `on`, an adult can claim a higher level than the real one. The chance depends on traits (more if bold, less if kind).
  - Children and traders choose by the claim, but copy what the person really knows.
  - Its own tests, and a new control `control-lies` with `lies = on`.
- **Change:** `lies = off`. Control: `control-lies`.
- **Guess:** trade spreads crafts faster, fewer are forgotten.

```
name = No Lies
change = nobody can claim a craft they do not have
guess = trade spreads crafts faster, fewer are forgotten
control = control-lies
lies = off
predict = craft up, losses down
```

No measure counts the speed of spreading. `craft` is a stand-in. The key `lies` is not valid today.

- **Automatic:** choosing the true best teacher should help, almost by construction. The question is how much, and if it reaches 5%.
- **Suspected cause:** people copy from the wrong person because of a false claim.
- **Cause-off check:** in both worlds, people can test a claim before they learn, so a lie never changes who is copied (a setting such as
  `lie_effect = 0`). `predict = craft same, losses same`.
- **Wrong if:** the interval of `craft` stays below +5% of the new control, or the interval of `losses` stays above -5%.
- **Model risk:** more knowledge can also mean more to forget. In Long Lives, `discoveries` rose from 37.82 to 79.86 and `losses` barely
  moved (49.30 to 48.51). So `losses` may be a poor measure of "forgotten". Losses per discovery could be better.

---

## Order of work

1. Done: `first_seed` setting.
2. Done: 2 and 3 with their checks.
3. Run 1 with the weak check. Add `raid_harm` if the result is interesting.
4. Decide if 4 or 5 is worth the engine work. 5 is the smaller one.
