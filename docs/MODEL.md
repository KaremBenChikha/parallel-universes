# Model description (ODD)

This follows the ODD protocol for agent-based models (Grimm et al. 2020). It describes the engine in `engine/src/sim.rs` and `engine/src/spec.rs`
as of 2026-12-24, with rule-led leaders. Goal: a reader can rebuild the model from this page alone. Names in `code` are settings that a universe file can
change; their values are in section 8. Every rate is an assumption. None is measured.

Notation: U is a uniform random number in [0, 1). N(m, s) is a normal random number with mean m and standard deviation s; it is never cut off. "With chance p" means U < p. |v| means the number of people of valley v, children included.
On a tie, the first one drawn or listed wins, unless we say otherwise. "Level of a valley" always means the level recorded at its last stock-taking (7.9).

## 1. Purpose and patterns

**Purpose.** To ask what changes in a small simulated society when one law of its world changes. The main use here: does it matter for people if the order in which
materials are joined matters? The model is a toy for theory. It does not describe or predict any real society.

**Patterns.** The model was not fitted to or compared with data. We only ask that a control world lives on for 1000 years, gains and loses crafts, and has
accidents and raids. This is a weakness (section 6 of the paper).

## 2. Entities, state variables and scales

**World.** The law (a 6x6 table), the target pairs of all recipes, the year.

**Valley** (6 by default). Its people; soil, from 0.2 to 1 except as noted in 7.3; whether it writes, and then one *book* per craft (7.13); its present policy; its leader or none; four craft levels; a memory of
losses; hunger; a harvest bonus. Valleys lie on a ring. The neighbours of a valley are the `neighbours` = 5 nearest ones, so with 6 valleys everybody is a neighbour of everybody.

**Person.** Age in years; four traits that never change (curious, careful, kind, bold); for each of four crafts (food, healing, shelter, power) a list of 0 to 10 recipes.
Persons have no sex, no family and no place other than their valley. An adult is 16 or older.

- **Trait value:** (k + 0.5) / 16 with k drawn evenly from 0 to 15, so from about 0.03 to 0.97. Traits are not inherited.
- **Length and level of a craft:** the *length* is how many recipes the person carries. The *level* is how many work, counted from the first one up to the first that fails.
  A person with recipes that work, work, fail, work has length 4 and level 2. Persons do not see which later recipes work.

**Scales.** One step is one year. A history is `years` = 1000 steps. Space is only the ring.

## 3. Process overview and scheduling

Each year, in this order:

1. The weather of the year is drawn for the whole world (7.2).
2. Each valley with people lives one year (valleys do not touch each other here):
   harvest and soil (7.3); then for each person, one after the other, ageing, death, and children to be born (7.4); 12-year-olds learn (7.5);
   each adult, one after the other, handles failing recipes and then may experiment (7.6, 7.7); victims of accidents are removed; newborns are added at age 0; the valley takes stock (7.9); a valley that writes updates its books (7.13).
3. Every `council` = 10 years, valleys decide one after the other in fixed order (7.10). A decision acts at once, so later valleys see its result.

A valley without people is skipped: its soil stays as it is until settlers come. A history ends early if nobody is left.

## 4. Design concepts

- **Basic principles.** Knowledge is copied between people with errors, and a small group can lose what it knows (as in Henrich 2004). New here: the law that says what two
  materials give can be changed, so that order matters more or less, while blind luck stays equal.
- **Emergence.** Population, craft levels, losses, accidents and raids come out of the rules. Death by age, birth rates and the scores of leaders are put in by hand.
- **Adaptation and objectives.** Only leaders choose. They take the action with the highest score plus noise. The score is a fixed formula, not a goal they pursue.
- **Learning.** People learn recipes. Nobody learns how to decide better.
- **Prediction.** None.
- **Sensing.** A child finds the most able of the adults it meets, without error. A leader knows its valley's hunger, losses and levels, and the size and levels of its neighbours, without error.
- **Interaction.** Copying, trade, raids, settling, and sharing one harvest.
- **Stochasticity.** Almost everything. Section 7.11 says which random stream is used where.
- **Collectives.** Valleys. They share soil, harvest, policy and writing.
- **Observation.** Twelve measures per history (7.12).

## 5. Initialization

- Each of 4 x 10 recipes gets two targets, each drawn evenly from the 6 materials. They hold for the whole world and the whole history.
- Each valley starts with `founders` = 20 people. Ages are drawn evenly from 5 to 39, traits at random. Nobody knows any recipe.
- Soil 1, no writing, no books, no leader, no hunger, no losses in memory, levels 0. The policy is Explore until the first council in year 10.

## 6. Input data

None. No outside data drives the model.

## 7. Submodels

### 7.1 The law, and when a recipe works

The six materials are numbers 0 to 5. The law is a table: `a·b` is the material you get from a first, then b.

- **Control:** a·b = (a + b) mod 6. Order never matters.
- **Order World:** the six permutations of three things, numbered 012, 021, 102, 120, 201, 210; a·b = first b, then a, as functions. Order matters in 18 of the 36 pairs.
- **Other laws:** any table where each material comes from exactly 6 of the 36 pairs. The laws of section 5.3 of the paper also hold each material once in every row and column.

A recipe is four materials (a, b, c, d). It works at place i of a craft when a·b equals the first target of that place and c·d the second.
A blind try works with chance 6/36 x 6/36 = 1/36 under every law.

### 7.2 Weather

World factor W = N(1, 0.08). With chance `drought` = 0.025, W is multiplied by `drought_harvest` = 0.6. Each valley then has its own factor C = W x N(1, 0.1).

### 7.3 Harvest, hunger and soil

With F the food level of the valley at its last stock-taking, and |v| its people at the start of the year:

    food   = land x soil x C x (1 + 0.25 F) x (1 - script_cost if the valley writes)
    ratio  = food x (1 + bonus) / |v|
    hunger = max(0, 1 - ratio)

The bonus is 0.3 in the year after a raid this valley started and won, else 0. It is used once.
Then soil changes: +`soil_gain` (0.01) if ratio > `soil_plenty` (1.1), else -`soil_loss` (0.004). The result is kept between 0.2 and 1.
Accidents and strong raids also cut soil (7.8, 7.10), and may push it below 0.2 until the next year. If `soil` is set to a number, soil always has that value and nothing changes it.

### 7.4 Ageing, death and birth

For each person: age rises by 1, then the person dies with chance

    h(age) x (1 - 0.07 H) + hunger_death x hunger

where H is the healing level of the valley and, with L = `lifespan` = 1,

    h(age) = 0.06                                     below age 5
             0.007 / L                                from 5 to below 45 L
             0.007 / L x 1.095 ^ ((age - 45 L) / L)   from 45 L

A survivor aged 18 to 40 L (both included, age after the rise) has one child this year with chance `births` / L x min(ratio, 1.15) (not below 0) x (1 + 0.04 S), where S is the shelter level and `births` = 0.15.
Newborns have random traits and no recipes. They join at the end of the year, so they cannot die in the year of their birth.

### 7.5 Learning and copying

Each person who turns 12 this year learns all four crafts once. The child meets 4 different adults of the valley, drawn evenly (10 if the policy is Teach; all adults if there are not more
than that). The same adults serve for all four crafts. For each craft it copies from the one with the highest level; on a tie, from the first one met.
If the valley has a book of that craft with a higher level than all adults met, the child copies from the book instead (7.13). If the valley has no more adults than that, they are met in the order of the list (7.11). With no adult, it learns nothing, ever, except by trade or experiment.

With `best` off (an extra test, not in the rebuild), one adult drawn evenly from the whole valley replaces the best one for all four crafts; books stay as they are.

To copy a craft is to copy all recipes the other person carries, also those that fail. For each recipe, for the pair (a, b) and then for the pair (c, d):

1. with chance `swap` x f the two materials change places;
2. with chance `substitute` x f the material that now stands first is replaced by one drawn evenly from all six (so 1 time in 6 nothing changes).

`swap` = 0.03 and `substitute` = 0.004. f = `script_factor` = 0.25 if the valley writes, else 1. The copy replaces all the person knew of that craft.

### 7.6 Failing recipes

For each adult and each craft where the level is below the length, once a year, in the order food, healing, shelter, power, the first of these that applies:

1. **Accident.** Only for power, and only if the length is at least 3: with chance 0.02 x (1.5 - careful) x `accident_chance` an accident happens (7.8) with size level = length. The person
   then forgets the first failing recipe and all after it.
2. **Repair.** With chance `repair` x careful (`repair` = 0.15) the person makes the two materials of one pair, chosen evenly, of the first failing recipe change places. If the whole recipe now works, the change is kept. If not, nothing changes.
3. **Giving up.** With chance 0.1 the person forgets the first failing recipe and all after it.

If the accident does not happen, the repair is tried; if no repair is tried, giving up is. So a person who tries a repair does not give up in the same year.

### 7.7 Experiments

After that, each adult experiments with chance 2 x `experiment` x curious (`experiment` = 0.01), three times that if the policy is Explore. The person picks evenly among the
crafts where all carried recipes work and fewer than 10 are carried. With no such craft nothing happens. Four materials are drawn evenly. If they work as the next recipe, it is added. If they
do not, and the craft is power, and the level is at least 3, an accident happens with chance 0.04 x `accident_chance`, with size level = level.

### 7.8 Accidents

First a number is drawn evenly from 1 to `accident_size` x (size level), with `accident_size` = 3 (the product is rounded down). Then it is cut to half of the living, rounded down, if it is higher.
The living do not include earlier victims of the same year or this year's newborns. The accident counts even with no victim. Victims are drawn evenly
from all living people of the valley, whatever their age or part in it. Soil is multiplied by 0.85.

**Why the law reaches accidents.** For a pair drawn at random, a flip breaks it with chance q = (pairs that depend on order) / 36. So copying breaks a recipe by a flip with chance about
1 - (1 - 0.03 q)² without writing. One failing recipe among three or more of power is enough for risk 1 of section 7.6. Under the control law q = 0 and only replaced materials break recipes.

### 7.9 Taking stock

The craft level of a valley is the highest level among its adults. Each craft whose level is lower than at the last stock-taking counts as one *loss*, however far it fell. The memory of losses
grows by 1 per loss, then is multiplied by 0.985. If the leader is gone, the place is empty. If nobody is left, writing, the books and the memory of losses are gone too; policy, hunger and bonus keep their last values.

Stock is also taken after a raid (both valleys) and after settling (both valleys), so in those years the memory fades more than once.

### 7.10 Councils

Trade, raid, write and settle happen once, at the council, not in each year until the next one. A valley with no adult decides nothing and keeps its policy.

**Leader.** A valley with adults but no leader draws up to 5 different adults evenly and takes the one with the highest bold + kind + age / 60. A leader stays until death or until leaving with settlers.

**Scores.** cu, ca, ki, bo are the leader's traits. M is the memory of losses, rounded to the nearest whole number. K is the sum of the four craft levels.

| Action | Possible if | Score |
|---|---|---|
| Explore | always | 0.35 + 0.7 cu |
| Teach | always | 0.3 + 0.6 ki + 0.15 M |
| Trade | a neighbour has people | 0.3 + 0.3 ki + 0.3 cu + 0.2 if such a neighbour has a higher K |
| Raid | same, and `war` is on | -0.4 + 0.9 bo + 1.2 hunger - 0.4 ki |
| Write | `writing` is on, not writing yet, K at least 3 | -0.1 + 0.6 ca + 0.22 M |
| Settle | a neighbour is empty, at least 30 people here | 0.2 + 0.5 bo + 0.8 min(1, people / 100) |

N(0, 0.15) is added to each score and the highest wins. The action is the policy until the next council.

- **Explore, Teach:** see 7.7 and 7.5.
- **Trade:** for each craft, take the neighbour with the highest recorded level. If it is higher than ours, one of our adults, drawn evenly and again for each craft, copies the craft from the adult who is best there at this moment (if there is one),
  as in 7.5. Here f = 0.25 only if both valleys write. The adult loses what they knew of that craft before.
- **Write:** the valley writes from now on, until it is empty. Writing costs `script_cost` = 0.08 of each harvest.
- **Raid:** the target is the neighbour with people for which 10 x (power level) + people is lowest. Force = people x (1 + 0.3 power level) x (0.7 + 0.6 U). The attacker wins only if its force is higher. The attacker takes stock first.
  With p the power level of the winner, each person dies with chance 0.06 (1 + 0.1 p) on the winning side and 0.2 (1 + 0.1 p) on the losing side. If p is 7 or more, the soil of the loser is
  multiplied by 0.4. If the attacker won, it gets the harvest bonus of 7.3.
- **Settle:** a third of the people (rounded down), drawn evenly, move to an empty neighbour, drawn evenly. The new valley writes if the old one does, starts without books, with levels 0 and no leader, keeps the policy, hunger and bonus it had when it emptied, and then takes stock.
  If its turn comes later in the same council, it already decides.

### 7.11 Random numbers

Each history has a seed. The generator is SplitMix64. The world has one stream (targets, weather, councils with trade and raids) and each valley has its own (founders, its weather factor C, everything in 7.3 to 7.8, and the errors of book copies in 7.13).
How a stream starts from the seed does not matter for averages.
**Order of the list.** The people of a valley form a list: founders first, survivors keep their order, newborns are added at the end, and settlers come in the order they were drawn. When a settler leaves, the last person of the list takes the free place.
So a history does not depend on the number of processor threads. Control and changed world of a pair use the same seed: same targets and same founders. After the first different event their draws are no longer in step.

### 7.12 Measures

| Measure | Meaning |
|---|---|
| `pop`, `valleys`, `scripts` | people, valleys with people, valleys that write, at the end |
| `peak` | largest total population at the end of any year, after the council if there is one |
| `craft` | sum of the four recorded craft levels of a valley, mean over all valleys at the end (an empty valley counts 0) |
| `discoveries`, `repairs` | successful experiments and repairs, by anybody, new to the world or not |
| `losses` | losses as in 7.9 |
| `accidents`, `accident_deaths` | number and victims |
| `wars`, `war_deaths` | raids, and deaths on both sides |

### 7.13 Books

Only if `books` is on (it is by default) and the valley writes. A book holds the recipes of one craft, as a person would: a list with a length and a level. It starts empty (level 0).

At the end of each year, after the yearly stock-taking and before a council (not after the extra ones of 7.9), for each craft whose valley level is higher than the level of its book: a new text is copied from the first adult listed who has that level, all recipes they
carry, with the errors of 7.5 and f = `script_factor`. If the level of the new text is higher than that of the book, it replaces the book. If not, the old book stays, and the valley tries again
next year. Books are not worn out by time, raids or accidents. They do not repair themselves: a failing recipe behind the working ones stays in the book and is copied too.

Only children of 12 learn from books, with the same errors f, and only if there is at least one adult in the valley. Books do not count as people: the level of a valley (7.9) falls when its last
expert dies, a loss is counted, and the level rises again when a reader turns 16. Trade is with people, not with books.

With `books` off, writing only makes copies more exact, as in the first round of results (git tag `model-1`).

## 8. Settings and their values in the control

| Setting | Value | | Setting | Value |
|---|---|---|---|---|
| `years` | 1000 | | `drought` | 0.025 |
| `valleys` | 6 | | `drought_harvest` | 0.6 |
| `founders` | 20 | | `soil` | live |
| `land` | 40 | | `soil_gain` | 0.01 |
| `neighbours` | 5 | | `soil_loss` | 0.004 |
| `council` | 10 | | `soil_plenty` | 1.1 |
| `swap` | 0.03 | | `hunger_death` | 0.22 |
| `substitute` | 0.004 | | `births` | 0.15 |
| `script_factor` | 0.25 | | `repair` | 0.15 |
| `script_cost` | 0.08 | | `accident_chance` | 1 |
| `experiment` | 0.01 | | `accident_size` | 3 |
| `lifespan` | 1 | | `writing`, `books`, `best`, `war` | on |

## 9. Known oddities

Found while writing this page. They are the same in every world we compare. They are described, not fixed, because a fix changes all results.

1. **The dead finish their year.** Victims of an accident are removed at the end of the year. Until then an adult victim can still repair, experiment, or cause one more accident. They cannot be chosen as a victim twice.
2. **Children are victims as often as adults**, although only adults handle recipes.
3. **Trade can destroy knowledge:** the adult who copies may have been the only expert, and the copy may contain errors. The recorded level is corrected only at the next stock-taking.
4. **A person with failing recipes in a craft cannot experiment in it** until they are repaired or forgotten.

## 10. Test of this page: a rebuild without the code

On 2026-12-24 a second program was written from this page only (`replication/rebuild.c`, in C, with its own random numbers), first without books, then brought up to date from the page with 7.13.
Its writer, an AI helper (Claude Sonnet), was told not to look at our code or results. Means per history, engine / rebuild, 5000 histories against 2000:

| Measure | Control | Order World | Order World, no flips | Nobody can write |
|---|---|---|---|---|
| `pop` | 161.65 / 160.64 | 161.53 / 161.61 | 162.01 / 162.77 | 167.60 / 167.06 |
| `peak` | 303.85 / 303.62 | 303.14 / 303.90 | 304.20 / 304.67 | 305.21 / 304.74 |
| `valleys` | 6.00 / 6.00 | 6.00 / 6.00 | 6.00 / 6.00 | 6.00 / 6.00 |
| `craft` | 24.70 / 24.73 | 23.76 / 23.74 | 24.75 / 24.64 | 22.96 / 22.93 |
| `discoveries` | 38.20 / 38.41 | 37.89 / 37.95 | 38.31 / 38.16 | 38.71 / 38.65 |
| `losses` | 43.02 / 43.20 | 43.75 / 43.85 | 42.93 / 42.75 | 50.37 / 50.16 |
| `repairs` | 0.00 / 0.00 | 147.31 / 146.73 | 3.47 / 3.46 | 0.00 / 0.00 |
| `accidents` | 10.56 / 10.40 | 23.66 / 23.18 | 10.49 / 10.31 | 13.82 / 13.60 |
| `accident_deaths` | 73.20 / 71.75 | 164.12 / 159.83 | 72.56 / 70.72 | 95.75 / 93.69 |
| `wars` | 11.82 / 12.01 | 11.53 / 11.60 | 11.94 / 11.88 | 11.56 / 11.64 |
| `war_deaths` | 85.26 / 85.89 | 81.57 / 81.44 | 85.79 / 85.36 | 84.27 / 84.15 |
| `scripts` | 4.59 / 4.63 | 4.70 / 4.71 | 4.63 / 4.61 | 0.00 / 0.00 |

None of the 44 comparisons differs by more than chance allows at 95% (about 2 would be expected if the programs were the same model). The largest gap is 1.8 standard errors (`wars`). The engine's spread was taken to be that of the rebuild.
The first round, without books, had 1 of 35.

**Limits.** The helper is an AI of the same family as the one that wrote the engine and this page, and a one-line project note with the direction of our main result was visible to it. It changed nothing
after seeing its results. It listed 23 unclear places in the first round and 7 in the second; those that matter are now settled in the text above. One small difference is left: when a child meets all
adults, the rebuild takes them in random order. An independent person should repeat this.

To repeat: `clang -O2 -o rebuild replication/rebuild.c -lm`, then `./rebuild abelian 0.03 1 2000` (A), `./rebuild ordered 0.03 1 2000` (B), `./rebuild ordered 0 1 2000` (C), `./rebuild abelian 0.03 1 2000 off` (D).
Outputs: `replication/A.txt` to `D.txt`.
