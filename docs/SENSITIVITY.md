# Do the results survive other numbers?

Many numbers in the engine are choices, not measurements. `pu sweep NAME` repeats a comparison with other values, given to both worlds.
Plans and guesses: `universes/*.sweep`, pushed in commit 73bb543 before the runs. 1000 pairs per row, fresh seeds 20001 to 21000.
Numbers below are copied by script from `results/sweeps/*.json`.

| Finding | One number at a time | All numbers at once (40 random worlds) | My guess |
|---|---|---|---|
| Order World: more accident deaths | 37 of 37 hold (+65% to +221%) | **40 of 40 hold** (+42% to +286%) | all, and at least 36 of 40: right |
| Dry World: more people | 29 of 37 hold | **24 of 40 hold**, 5 clearly go the other way | at least 25 of 40: wrong by one |

"Holds" means the usual verdict "right": clear of chance and at least 5%. The 37 rows include one where nothing is changed.

- **Order World is solid inside this model.** More order mistakes when copying (`swap`) give a bigger effect: +65% at half, +221% at double.
- **Dry World is conditional.** The increase disappears when soil recovers half as fast (guessed), when hunger kills half as easily, or when a dry
  year is mild. It fits the soil explanation: hunger must first cut the population, then the soil must recover.
- **Not covered:** decision scores of leaders, death rates by age, the bonuses of each craft level, soil burned by accidents and raids, 6 valleys, 1000 years.
  Half to double is also a choice. The rows share the same seeds, so they are not independent.

## Order World: `accident_deaths up`, one number at a time

| Changed | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|
| `nothing` | 64.7 | 146.0 | +81.3 ± 7.5 | +125.7% | right |
| `swap = 0.015` | 65.2 | 107.6 | +42.4 ± 5.8 | +65.1% | right |
| `swap = 0.06` | 64.0 | 205.5 | +141.5 ± 9.6 | +221.1% | right |
| `substitute = 0.002` | 53.2 | 135.2 | +81.9 ± 6.4 | +153.9% | right |
| `substitute = 0.008` | 90.2 | 167.5 | +77.3 ± 8.7 | +85.7% | right |
| `experiment = 0.005` | 17.9 | 48.5 | +30.5 ± 4.2 | +170.0% | right |
| `experiment = 0.02` | 191.0 | 359.3 | +168.2 ± 10.6 | +88.1% | right |
| `drought = 0.0125` | 63.5 | 139.1 | +75.6 ± 7.1 | +119.0% | right |
| `drought = 0.05` | 72.0 | 160.6 | +88.5 ± 7.7 | +122.9% | right |
| `script_factor = 0.125` | 59.1 | 128.7 | +69.7 ± 6.5 | +117.9% | right |
| `script_factor = 0.5` | 70.8 | 172.7 | +101.9 ± 8.4 | +143.8% | right |
| `script_cost = 0.04` | 66.8 | 142.4 | +75.6 ± 7.3 | +113.3% | right |
| `script_cost = 0.16` | 62.8 | 135.5 | +72.7 ± 6.9 | +115.9% | right |
| `land = 20` | 20.7 | 43.5 | +22.8 ± 3.4 | +109.9% | right |
| `land = 80` | 205.7 | 466.0 | +260.3 ± 16.6 | +126.5% | right |
| `council = 5` | 77.7 | 155.6 | +77.9 ± 7.1 | +100.2% | right |
| `council = 20` | 54.9 | 126.5 | +71.5 ± 6.9 | +130.3% | right |
| `founders = 10` | 63.9 | 141.7 | +77.8 ± 7.0 | +121.8% | right |
| `founders = 40` | 63.6 | 140.9 | +77.3 ± 7.1 | +121.5% | right |
| `accident_chance = 0.5` | 33.5 | 74.2 | +40.7 ± 4.0 | +121.6% | right |
| `accident_chance = 2` | 124.4 | 270.8 | +146.4 ± 13.1 | +117.7% | right |
| `accident_size = 1.5` | 35.1 | 77.5 | +42.4 ± 4.0 | +121.0% | right |
| `accident_size = 6` | 99.0 | 245.8 | +146.8 ± 12.7 | +148.2% | right |
| `soil_gain = 0.005` | 32.8 | 72.2 | +39.5 ± 4.2 | +120.4% | right |
| `soil_gain = 0.02` | 176.1 | 355.1 | +179.1 ± 14.0 | +101.7% | right |
| `soil_loss = 0.002` | 137.1 | 276.1 | +138.9 ± 10.0 | +101.3% | right |
| `soil_loss = 0.008` | 37.4 | 82.1 | +44.7 ± 5.1 | +119.6% | right |
| `hunger_death = 0.11` | 65.2 | 137.4 | +72.2 ± 7.2 | +110.7% | right |
| `hunger_death = 0.44` | 161.8 | 311.8 | +149.9 ± 10.9 | +92.6% | right |
| `repair = 0.075` | 62.4 | 149.2 | +86.9 ± 7.5 | +139.3% | right |
| `repair = 0.3` | 68.4 | 143.7 | +75.3 ± 7.3 | +110.1% | right |
| `births = 0.12` | 115.0 | 247.0 | +132.0 ± 9.8 | +114.8% | right |
| `births = 0.2` | 35.0 | 78.3 | +43.2 ± 5.0 | +123.3% | right |
| `soil_plenty = 1.0` | 145.2 | 308.2 | +163.0 ± 10.7 | +112.2% | right |
| `soil_plenty = 1.2` | 45.0 | 94.1 | +49.1 ± 5.4 | +109.3% | right |
| `drought_harvest = 0.4` | 75.7 | 168.8 | +93.1 ± 8.3 | +123.0% | right |
| `drought_harvest = 0.8` | 60.6 | 134.4 | +73.8 ± 6.7 | +121.9% | right |

## Dry World: `pop up`, one number at a time

| Changed | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|
| `nothing` | 157.6 | 170.3 | +12.7 ± 3.5 | +8.0% | right |
| `swap = 0.015` | 157.5 | 171.1 | +13.6 ± 3.6 | +8.7% | right |
| `swap = 0.06` | 155.7 | 170.8 | +15.0 ± 3.5 | +9.7% | right |
| `substitute = 0.002` | 155.2 | 173.1 | +17.9 ± 3.4 | +11.5% | right |
| `substitute = 0.008` | 156.3 | 170.1 | +13.8 ± 3.5 | +8.8% | right |
| `experiment = 0.005` | 139.6 | 160.2 | +20.6 ± 3.5 | +14.8% | right |
| `experiment = 0.02` | 190.4 | 194.4 | +4.0 ± 3.1 | +2.1% | too small to matter |
| `script_factor = 0.125` | 155.3 | 170.2 | +14.9 ± 3.4 | +9.6% | right |
| `script_factor = 0.5` | 156.5 | 173.0 | +16.6 ± 3.6 | +10.6% | right |
| `script_cost = 0.04` | 162.5 | 175.9 | +13.4 ± 3.6 | +8.2% | right |
| `script_cost = 0.16` | 147.7 | 161.4 | +13.6 ± 3.2 | +9.2% | right |
| `land = 20` | 90.1 | 103.8 | +13.8 ± 2.4 | +15.3% | right |
| `land = 80` | 338.3 | 349.9 | +11.6 ± 5.4 | +3.4% | too small to matter |
| `council = 5` | 171.4 | 185.5 | +14.1 ± 3.8 | +8.2% | right |
| `council = 20` | 146.5 | 161.5 | +15.0 ± 3.1 | +10.2% | right |
| `founders = 10` | 156.1 | 170.9 | +14.8 ± 3.5 | +9.5% | right |
| `founders = 40` | 155.4 | 171.3 | +15.9 ± 3.3 | +10.3% | right |
| `accident_chance = 0.5` | 154.1 | 171.8 | +17.7 ± 3.4 | +11.5% | right |
| `accident_chance = 2` | 159.9 | 172.0 | +12.1 ± 3.4 | +7.6% | right |
| `accident_size = 1.5` | 151.8 | 165.0 | +13.2 ± 3.1 | +8.7% | right |
| `accident_size = 6` | 160.9 | 174.9 | +14.0 ± 3.7 | +8.7% | right |
| `soil_gain = 0.005` | 116.9 | 115.7 | -1.1 ± 2.3 | -1.0% | wrong |
| `soil_gain = 0.02` | 299.5 | 329.0 | +29.5 ± 7.0 | +9.9% | right |
| `soil_loss = 0.002` | 193.8 | 224.6 | +30.8 ± 4.0 | +15.9% | right |
| `soil_loss = 0.008` | 132.5 | 136.7 | +4.2 ± 2.9 | +3.1% | too small to matter |
| `hunger_death = 0.11` | 171.1 | 172.7 | +1.6 ± 3.8 | +0.9% | wrong |
| `hunger_death = 0.44` | 214.7 | 406.1 | +191.4 ± 6.3 | +89.2% | right |
| `repair = 0.075` | 157.6 | 173.1 | +15.5 ± 3.4 | +9.9% | right |
| `repair = 0.3` | 158.4 | 172.8 | +14.3 ± 3.5 | +9.1% | right |
| `births = 0.12` | 195.4 | 215.4 | +20.0 ± 4.5 | +10.2% | right |
| `births = 0.2` | 132.0 | 135.7 | +3.8 ± 2.8 | +2.8% | too small to matter |
| `soil_plenty = 1.0` | 202.8 | 238.7 | +36.0 ± 4.1 | +17.7% | right |
| `soil_plenty = 1.2` | 137.6 | 144.6 | +7.0 ± 3.1 | +5.1% | right |
| `drought_harvest = 0.4` | 166.8 | 228.0 | +61.2 ± 4.8 | +36.7% | right |
| `drought_harvest = 0.8` | 154.6 | 152.6 | -2.1 ± 3.2 | -1.3% | wrong |
| `world drought = 0.05` | 157.6 | 161.1 | +3.5 ± 3.3 | +2.2% | too small to matter |
| `world drought = 0.2` | 157.6 | 191.2 | +33.6 ± 3.8 | +21.3% | right |

## Order Steps: the more order matters, the more accident deaths

24 random laws in six steps, 2000 pairs per law, seeds 30001 to 32000. In every law each row and column of the table holds all six materials
once, so blind luck and the harm of one wrong material are equal. Plan and five guesses committed first (4beb64f). Source:
`results/sweeps/order-steps.json`. Measure: accident deaths.

| Pairs where order matters | Control | Mean of 4 laws | Lowest to highest law | Change | Verdict "right" |
|---|---|---|---|---|---|
| 0 of 36 | 64.0 | 64.8 | 64.2 to 65.5 | +1% | 0 of 4 |
| 6 of 36 | 64.0 | 93.7 | 92.9 to 95.5 | +46% | 4 of 4 |
| 12 of 36 | 64.0 | 119.6 | 117.9 to 121.5 | +87% | 4 of 4 |
| 18 of 36 | 64.0 | 146.1 | 141.1 to 152.2 | +128% | 4 of 4 |
| 24 of 36 | 64.0 | 166.8 | 164.1 to 170.1 | +161% | 4 of 4 |
| 30 of 36 | 64.0 | 184.8 | 182.0 to 186.5 | +189% | 4 of 4 |
| 30 of 36, no flips when copying | 64.8 | 64.3 | 61.9 to 66.4 | -1% | 0 of 4 |

All five guesses were right: the mean rises at every step; all 20 laws from 6 up get "right"; no law at 0 does; Order World's own law (18 of 36, 139.8)
lies between steps 12 and 24; without flips, no law at 30 gets "right". The laws of one step never overlap with those of the next.

## Why writing does not help (Forgetting World)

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

**Proposed fix, not done:** a valley that writes keeps a *book* per craft, a copy of the best recipes any of its adults has had. A 12-year-old learns from the book if it is better than
the adults met. So a craft can come back after its last expert dies. Making the book has the same copying errors as today, the cost stays, and the book is gone when the valley empties.
All results with writing on must then be repeated on fresh seeds, and MODEL.md and its rebuild updated.
