# Do the results survive other numbers?

Many numbers in the engine are choices, not measurements. `pu sweep NAME` repeats a comparison with other values, given to both worlds.

**Second round, 2026-12-24.** The model now has books, so everything was run again. Guesses pushed in commit 9b070e4 before any run, fresh seeds:
60001 to 61000 (Order World, Dry World, 1000 pairs per row), 70001 to 72000 (Order Steps, 2000), 80001 to 82000 (writing, 2000). Tables are made by script from `results/sweeps/*.json`.
The first round, without books, is kept in git tag `model-1`.

| Finding | One number at a time | All numbers at once (40 random worlds) | My guess | First round, no books |
|---|---|---|---|---|
| Order World: more accident deaths | 37 of 37 hold (+66% to +200%) | **40 of 40 hold** (+38% to +269%) | at least 75 of 77: right | 77 of 77 |
| Dry World: more people | 28 of 37 hold | **22 of 40 hold**, 5 clearly go the other way | 45 to 61 of 77: right (50) | 53 of 77 |

"Holds" means the usual verdict "right": clear of chance and at least 5%. The 37 rows include one where nothing is changed.

- **Order World is solid inside this model.** More order mistakes when copying (`swap`) give a bigger effect.
- **Dry World is conditional.** The increase disappears when soil recovers half as fast, when hunger kills half as easily, or when a dry
  year is mild. It fits the soil explanation: hunger must first cut the population, then the soil must recover.
- **Not covered:** decision scores of leaders, death rates by age, the bonuses of each craft level, soil burned by accidents and raids, 6 valleys, 1000 years.
  Half to double is also a choice. The rows share the same seeds, so they are not independent.

## Order World: `accident_deaths up`, one number at a time

| Changed | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|
| `nothing` | 74.9 | 162.3 | +87.4 ± 8.1 | +116.7% | right |
| `swap = 0.015` | 71.9 | 119.4 | +47.5 ± 5.8 | +66.0% | right |
| `swap = 0.06` | 77.6 | 232.6 | +155.0 ± 10.5 | +199.7% | right |
| `substitute = 0.002` | 59.2 | 150.8 | +91.6 ± 7.3 | +154.8% | right |
| `substitute = 0.008` | 99.1 | 182.7 | +83.6 ± 9.0 | +84.4% | right |
| `experiment = 0.005` | 19.6 | 54.2 | +34.6 ± 4.4 | +176.8% | right |
| `experiment = 0.02` | 205.1 | 417.5 | +212.3 ± 11.0 | +103.5% | right |
| `drought = 0.0125` | 70.0 | 157.5 | +87.6 ± 7.4 | +125.2% | right |
| `drought = 0.05` | 80.2 | 174.8 | +94.7 ± 7.9 | +118.0% | right |
| `script_factor = 0.125` | 69.2 | 149.0 | +79.8 ± 7.1 | +115.3% | right |
| `script_factor = 0.5` | 83.9 | 199.6 | +115.7 ± 9.3 | +137.9% | right |
| `script_cost = 0.04` | 75.8 | 168.4 | +92.6 ± 8.1 | +122.2% | right |
| `script_cost = 0.16` | 70.1 | 153.3 | +83.2 ± 7.6 | +118.8% | right |
| `land = 20` | 21.5 | 45.9 | +24.4 ± 3.2 | +113.3% | right |
| `land = 80` | 242.4 | 586.9 | +344.5 ± 17.3 | +142.1% | right |
| `council = 5` | 87.2 | 192.1 | +104.9 ± 7.7 | +120.4% | right |
| `council = 20` | 57.0 | 140.9 | +83.9 ± 7.1 | +147.4% | right |
| `founders = 10` | 71.5 | 164.7 | +93.2 ± 7.7 | +130.2% | right |
| `founders = 40` | 73.0 | 169.8 | +96.9 ± 8.1 | +132.8% | right |
| `accident_chance = 0.5` | 38.1 | 83.6 | +45.5 ± 4.2 | +119.4% | right |
| `accident_chance = 2` | 144.6 | 295.1 | +150.6 ± 13.7 | +104.2% | right |
| `accident_size = 1.5` | 41.8 | 85.4 | +43.7 ± 4.2 | +104.5% | right |
| `accident_size = 6` | 116.0 | 266.8 | +150.8 ± 13.9 | +130.0% | right |
| `soil_gain = 0.005` | 38.0 | 81.0 | +42.9 ± 4.8 | +112.9% | right |
| `soil_gain = 0.02` | 196.5 | 446.5 | +249.9 ± 14.5 | +127.2% | right |
| `soil_loss = 0.002` | 159.0 | 325.4 | +166.4 ± 10.4 | +104.6% | right |
| `soil_loss = 0.008` | 42.4 | 91.0 | +48.6 ± 5.3 | +114.7% | right |
| `hunger_death = 0.11` | 75.9 | 165.9 | +90.0 ± 7.7 | +118.4% | right |
| `hunger_death = 0.44` | 181.5 | 363.7 | +182.2 ± 11.7 | +100.4% | right |
| `repair = 0.075` | 73.1 | 167.0 | +93.9 ± 7.8 | +128.5% | right |
| `repair = 0.3` | 74.6 | 159.0 | +84.4 ± 7.9 | +113.1% | right |
| `births = 0.12` | 125.2 | 274.7 | +149.5 ± 10.6 | +119.4% | right |
| `births = 0.2` | 39.7 | 85.3 | +45.6 ± 5.2 | +114.8% | right |
| `soil_plenty = 1.0` | 162.7 | 349.4 | +186.7 ± 11.2 | +114.7% | right |
| `soil_plenty = 1.2` | 46.2 | 111.6 | +65.4 ± 6.4 | +141.5% | right |
| `drought_harvest = 0.4` | 87.5 | 185.1 | +97.6 ± 8.3 | +111.6% | right |
| `drought_harvest = 0.8` | 67.6 | 155.7 | +88.1 ± 7.7 | +130.2% | right |

## Dry World: `pop up`, one number at a time

| Changed | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|
| `nothing` | 161.0 | 174.8 | +13.8 ± 3.5 | +8.6% | right |
| `swap = 0.015` | 160.9 | 174.9 | +14.0 ± 3.4 | +8.7% | right |
| `swap = 0.06` | 163.9 | 176.0 | +12.1 ± 3.5 | +7.4% | right |
| `substitute = 0.002` | 161.4 | 175.9 | +14.6 ± 3.5 | +9.0% | right |
| `substitute = 0.008` | 162.0 | 177.9 | +15.9 ± 3.6 | +9.8% | right |
| `experiment = 0.005` | 140.7 | 162.5 | +21.7 ± 3.6 | +15.4% | right |
| `experiment = 0.02` | 201.1 | 202.2 | +1.1 ± 2.9 | +0.6% | wrong |
| `script_factor = 0.125` | 161.9 | 175.2 | +13.3 ± 3.5 | +8.2% | right |
| `script_factor = 0.5` | 162.2 | 175.7 | +13.5 ± 3.6 | +8.3% | right |
| `script_cost = 0.04` | 168.4 | 180.5 | +12.1 ± 3.7 | +7.2% | right |
| `script_cost = 0.16` | 152.3 | 164.8 | +12.5 ± 3.5 | +8.2% | right |
| `land = 20` | 89.7 | 104.0 | +14.2 ± 2.3 | +15.8% | right |
| `land = 80` | 365.9 | 372.8 | +7.0 ± 5.3 | +1.9% | too small to matter |
| `council = 5` | 178.2 | 192.1 | +13.8 ± 4.0 | +7.8% | right |
| `council = 20` | 151.1 | 165.5 | +14.4 ± 3.3 | +9.5% | right |
| `founders = 10` | 162.7 | 176.5 | +13.8 ± 3.8 | +8.5% | right |
| `founders = 40` | 160.8 | 176.9 | +16.1 ± 3.6 | +10.0% | right |
| `accident_chance = 0.5` | 158.8 | 172.8 | +14.1 ± 3.4 | +8.8% | right |
| `accident_chance = 2` | 164.9 | 176.7 | +11.8 ± 3.6 | +7.2% | right |
| `accident_size = 1.5` | 158.1 | 171.8 | +13.7 ± 3.3 | +8.7% | right |
| `accident_size = 6` | 167.3 | 182.4 | +15.1 ± 3.8 | +9.0% | right |
| `soil_gain = 0.005` | 120.0 | 120.6 | +0.6 ± 2.6 | +0.5% | wrong |
| `soil_gain = 0.02` | 311.9 | 341.5 | +29.7 ± 7.4 | +9.5% | right |
| `soil_loss = 0.002` | 202.6 | 226.1 | +23.5 ± 3.9 | +11.6% | right |
| `soil_loss = 0.008` | 133.4 | 139.6 | +6.2 ± 3.0 | +4.6% | too small to matter |
| `hunger_death = 0.11` | 175.6 | 176.9 | +1.3 ± 3.8 | +0.7% | wrong |
| `hunger_death = 0.44` | 214.5 | 386.8 | +172.3 ± 6.1 | +80.3% | right |
| `repair = 0.075` | 160.2 | 176.8 | +16.6 ± 3.5 | +10.4% | right |
| `repair = 0.3` | 160.7 | 175.5 | +14.8 ± 3.4 | +9.2% | right |
| `births = 0.12` | 197.8 | 215.5 | +17.7 ± 4.3 | +8.9% | right |
| `births = 0.2` | 135.8 | 142.2 | +6.3 ± 3.0 | +4.6% | too small to matter |
| `soil_plenty = 1.0` | 207.2 | 233.8 | +26.6 ± 4.0 | +12.8% | right |
| `soil_plenty = 1.2` | 139.1 | 145.0 | +5.9 ± 3.2 | +4.2% | too small to matter |
| `drought_harvest = 0.4` | 173.4 | 228.3 | +54.9 ± 4.7 | +31.7% | right |
| `drought_harvest = 0.8` | 156.4 | 156.6 | +0.2 ± 3.3 | +0.1% | wrong |
| `world drought = 0.05` | 161.0 | 164.6 | +3.5 ± 3.4 | +2.2% | too small to matter |
| `world drought = 0.2` | 161.0 | 192.8 | +31.7 ± 3.7 | +19.7% | right |

## Order Steps: the more order matters, the more accident deaths

24 random laws in six steps, 2000 pairs per law. In every law each row and column of the table holds all six materials
once, so blind luck and the harm of one wrong material are equal. Source: `results/sweeps/order-steps.json`. Measure: accident deaths.

| Pairs where order matters | Control | Mean of 4 laws | Lowest to highest law | Change | Verdict "right" |
|---|---|---|---|---|---|
| 0 of 36 | 72.6 | 71.5 | 70.3 to 72.4 | -2% | 0 of 4 |
| 6 of 36 | 72.6 | 105.1 | 103.4 to 106.7 | +45% | 4 of 4 |
| 12 of 36 | 72.6 | 133.1 | 130.3 to 135.4 | +83% | 4 of 4 |
| 18 of 36 | 72.6 | 165.0 | 160.7 to 169.9 | +127% | 4 of 4 |
| 24 of 36 | 72.6 | 187.3 | 184.7 to 192.2 | +158% | 4 of 4 |
| 30 of 36 | 72.6 | 211.5 | 209.3 to 212.6 | +191% | 4 of 4 |
| 30 of 36, no flips when copying | 71.7 | 71.5 | 70.7 to 72.8 | -0% | 0 of 4 |

The same five guesses as in the first round are right again: the mean rises at every step; all 20 laws from 6 up get "right"; no law at 0 does; Order World's own
law (18 of 36, 157.8) lies between steps 12 and 24; without flips, no law at 30 gets "right". The laws of one step never overlap with those of the next.

## Writing helps because of the books

Measure: craft level at the end. Guess: with books off the gain is gone, with books on every row gets "right". Right in all six rows. Source: `results/sweeps/forgetting.json`.

| Both worlds | Craft with writing | without | Change (95%) | Verdict on "craft down" |
|---|---|---|---|---|
| as today | 24.7 | 22.9 | -7.2% ± 0.9 | right |
| books = off | 22.6 | 22.9 | +1.3% ± 1.0 | wrong |
| script_cost = 0 | 25.1 | 22.9 | -8.6% ± 1.0 | right |
| books = off, script_cost = 0 | 23.1 | 22.9 | -0.7% ± 1.0 | wrong |
| law = ordered (18 of 36 pairs depend on order) | 23.7 | 21.5 | -9.4% ± 1.0 | right |
| books = off, law = ordered (18 of 36 pairs depend on order) | 21.6 | 21.5 | -0.6% ± 1.0 | wrong |

**Not a discovery about the world.** Books were added because writing did not help, so it is no surprise that it helps now. What the table shows is that the gain comes from the books and not
from more exact copies.

## First round: why writing did not help

This was measured before books existed (git tag `model-1`, where the plans and both result files are).

2000 pairs per row, seeds 40001 to 42000, plan and guesses committed first (c96caae). Exploratory: the first result was known. The first try of the people
test was stopped by the heat guard before it saved anything, and was run again unchanged. Source: `results/sweeps/forgetting.json` and `forgetting-people.json`.

| Both worlds | Craft with writing | without | People with writing | without |
|---|---|---|---|---|
| as today | 22.6 | 23.1 (+2.0% ± 0.9) | 156.6 | 169.3 (+8.1% ± 1.5) |
| script_cost = 0 | 23.1 | 23.1 (+0.1% ± 1.0) | 167.0 | 169.3 (+1.4% ± 1.5) |
| script_cost = 0, script_factor = 0 | 23.2 | 23.1 (-0.6% ± 0.9) | 166.0 | 169.3 (+2.0% ± 1.4) |
| script_cost = 0, substitute = 0.02 | 21.9 | 21.4 (-2.2% ± 1.0) | 165.6 | 166.5 (+0.5% ± 1.4) |
| script_cost = 0, substitute = 0.04 | 20.8 | 19.5 (-6.2% ± 0.9) | 163.4 | 160.5 (-1.8% ± 1.4) |
| substitute = 0.02 | 21.8 | 21.4 (-1.7% ± 1.0) | 156.7 | 166.5 (+6.3% ± 1.5) |
| substitute = 0.04 | 20.6 | 19.5 (-5.4% ± 0.9) | 154.1 | 160.5 (+4.2% ± 1.5) |
| law = ordered (18 of 36 pairs depend on order) | 21.7 | 21.3 (-1.8% ± 1.0) | 156.0 | 166.8 (+6.9% ± 1.5) |
| law = ordered, script_cost = 0 (18 of 36 pairs depend on order) | 21.9 | 21.3 (-2.7% ± 0.9) | 164.5 | 166.8 (+1.4% ± 1.4) |

**Cause.** Writing in this model stores nothing. It only makes copies more exact.

- **The harm is the price of food:** scribes cost 8% of each harvest. When writing is free, the difference in people is 2% or less.
- **The benefit is close to nothing:** even free and perfect writing does not raise craft measurably. Copying errors are rare, and most lost crafts are not lost by copying. In the runs of
  Curious World (seeds 10001 to 15000), a world without wrong materials loses as many crafts as the normal one (49.4 against 49.4): the last person who knew it dies.
- Writing matters only when errors are 10 times as common (`substitute = 0.04`).
- It does cut accident deaths (65.5 with, 96.1 without), so it is not useless, only too narrow.

**Guesses.** People: right (more without writing today, within 5% when free). Craft: right for the rows with 10 times the errors; too hopeful for free writing, which I expected to help
a little and which did not help measurably.

**Fix, done the same day:** books (MODEL.md, 7.13).

## Copy Anybody: does the result need children who copy the best?

Vaesen et al. (2016) object to models where everybody learns from the best person around. Switch `best = off`: one random adult for all crafts. 5000 pairs per row, seeds 90001 to 95000,
guess committed first (e3a4fc9). Source: `results/sweeps/copy-anybody.json`. Measure: accident deaths, Order World against its control.

| Both worlds | Control | Order World | Difference | Verdict |
|---|---|---|---|---|
| children copy the best they meet | 72.65 | 165.38 | +92.73 ± 3.54 | right |
| one random adult | 21.82 | 35.39 | +13.57 ± 1.36 | right |
| one random adult, no books | 0.48 | 0.63 | +0.15 ± 0.12 | right (unclear with the strict interval) |
| one random adult, no writing | 0.71 | 0.72 | +0.02 ± 0.15 | unclear |

**Guess:** "right" in every row. Wrong for the last. **Reason:** knowledge does not build up. In 200 control histories (seeds from 1, a side check without a guess) the mean craft level falls from 25.2 to 16.5 with
random adults, and to 4.9 without books or 4.8 without writing. Nobody knows enough power to be dangerous. **So the main result has a condition:** a society that can build up knowledge, by good teachers or by books.
