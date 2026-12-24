# Paper outline and first draft

Working title: **Change one law: paired simulated worlds with a guess written first**

**Update 2026-12-24, after this draft:** the engine now has a `first_seed` setting and results record the commit of the guess (items 1
and 7 of section 8 are possible now). Seven universes were run that way: see Dry World and Curious World in `docs/UNIVERSES.md`.
The text below does not include them yet, except section 5.1.

Status: outline, not ready to submit. Order follows the research template (introduction, method, results). In the real paper every
number and table must be written by a script from `results/*.json`. The tables below were copied from those files on 2026-12-24.

## Abstract (draft)

"What if" questions about societies are easy to ask and hard to test. We present a small tool that turns such a question into a
test inside a simulated world. Each *universe* is a text file that changes one law of an agent-based model and carries a written,
checkable guess. The tool runs 5000 pairs of 1000-year histories, control and universe with the same seeds, and gives a verdict that
asks for two things: a difference clear of chance at 95%, and a size of at least 5% of the control. A second universe switches the
suspected cause off. As an example, we change how materials combine from the commutative group Z6 to the smallest non-commutative
group S3, while the odds of a blind try stay equal. The guess, that crafts are forgotten more often, is not confirmed: the difference
is real but about 1%. Deaths from accidents, which were not in the guess, rise from 65.5 to 145.5 per history, and the gap disappears
when copying no longer flips the order. These are statements about the model, not about real societies. The guesses in this first set
were put in checkable form after earlier results had been seen, so the set shows the method and is not a preregistered study.

## 1. Introduction

- **Problem.** With a simulation it is easy to change several things, look at many outputs, and tell a story after.
- **Idea.** Make the honest path the easy path: one change per file, no run without a guess, an automatic verdict, a check of the cause.
- **Research question.** Can a small fixed procedure (one change, guess first, paired control, cause-off check) separate a real effect
  of a changed law from chance, from trivial effects, and from a wrong explanation?
- **Example question.** Does knowledge that is copied from person to person survive less well when the order of operations matters?
- **What is new (first check on 2026-12-24, section 2.1):** lead with the finding, not with the tool. We found no earlier model that compares a
  world where order matters with one where it does not, at equal blind luck, with copying that can flip the order. The tool is a method
  section: each of its parts exists elsewhere.

## 2. Related work

Only pages that were opened on 2026-12-24 are cited. For most, only the abstract or a part was read. Read them in full before citing.

| Topic | Found | Use here |
|---|---|---|
| Same random numbers in both runs | Klein, Abeysuriya, Stuart, Kerr (2024), [arXiv:2409.02086](https://arxiv.org/abs/2409.02086) | Same seed is not enough: after the first different draw, a sequential generator is out of step. This is a limit of our pairs (section 6) |
| Preregistration of simulation studies | Center for Open Science (2025), [simulation studies template](https://www.cos.io/blog/introducing-the-simulation-studies-preregistration-template) | Made for simulation studies, based on the ADEMP framework. Compare our `predict` line with it |
| Describing agent-based models | Grimm et al. (2020), JASSS 23(2) 7, [ODD protocol, second update](https://jasss.soc.surrey.ac.uk/23/2/7.html) | The model description should follow ODD |
| Sensitivity analysis | ten Broeke, van Voorn, Ligtenberg (2016), JASSS 19(1) 5, [article](https://jasss.soc.surrey.ac.uk/19/1/5.html) | Suggests one-factor-at-a-time first, then a global method |
| Loss of skills in small populations | Henrich (2004), American Antiquity 69(2), 197-214, [abstract](https://www.cambridge.org/core/journals/american-antiquity/article/abs/demography-and-cultural-evolution-how-adaptive-cultural-processes-can-produce-maladaptive-lossesthe-tasmanian-case/8CD08CC61E6FACF59EC02659B2BDA43C) | The closest classic model: copying errors and population size |
| Societies of AI agents | Park et al. (2023), [arXiv:2304.03442](https://arxiv.org/abs/2304.03442) | Background for AI-led valleys |

### 2.1 Is it new? (searched 2026-12-24)

**Verdict: the order comparison looks new so far. The tool alone is not new enough.** This rests on about 20 web searches and on the papers
below, not on a systematic review. "We found none" is not "there is none".

**The finding: worlds with and without order.**

| Work | What it does | Difference from ours | Read |
|---|---|---|---|
| Miu, Morgan (2020), [Evolutionary Human Sciences 2, e43](https://doi.org/10.1017/ehs.2020.42) | Agents copy recipes of 10 steps, a step depends on the two before it | Errors replace a step, never swap two. No world without order. No accidents | main text |
| Scanlon, Lobb, Tehrani, Kendal (2019), [Evolutionary Human Sciences 1, e17](https://doi.org/10.1017/ehs.2019.17) | Copying errors in knots made of two parts in sequence | Closest idea of error on ordered parts. No swap of two steps, no comparison of laws, no harm | main text |
| Yaman, Tian, Lindström (2026), [PNAS, arXiv:2510.12837](https://arxiv.org/abs/2510.12837) | People and agents combine items | Counts combinations ignoring order | part |
| Derex, Boyd (2015), [The foundations of the human cultural niche](https://www.nature.com/articles/ncomms9398) | Well-known tool-building game | A 2024 methods paper is reported to say item order has no effect | search excerpt only |
| Mesoudi, O'Brien (2008), The learning and transmission of hierarchical cultural recipes, Biological Theory 3, 63-72 | Agents learn 5 recipes of 25 actions, whole, in subunits or one by one. Finding: subunits win when learning has error and cost and subunits repeat | **Not our idea, but the closest ancestor; cite it early.** An error there means an action is not learned (and may cost the subunit or recipe learned so far); two actions never swap places, and no world where order matters is compared with one where it does not. Success is fitness; no accidents. A recipe with one wrong action is worth nothing, as in ours | full text, from the author's site |
| Charbonneau (2015), All innovations are equal, but some more than others, Biological Theory 10, 322-335 | How recipes can be modified | **Must be read:** may discuss changing the order of steps | search excerpt only |
| Thompson et al. (2022), [Science 376](https://doi.org/10.1126/science.abn0915) | People pass on algorithms | To read | title only |

**A good opening for the introduction:** at least one recent study of this kind ignores order by design, while many real techniques depend on it.

**The tool.**

| Part of `pu` | Already exists in |
|---|---|
| Machine-readable guess, automatic runs and test | Lorig et al. (2017), [Winter Simulation Conference](https://www.informs-sim.org/wsc17papers/includes/files/106.pdf); Doud, Yilmaz (2017), [same conference](https://www.informs-sim.org/wsc17papers/includes/files/102.pdf), tried on an agent-based model of liver cells |
| Minimum size inside the guess | Lorig et al. (2017): their example tests "more than 10%" |
| Commit that proves the guess came first | Kassis (2026), [arXiv:2612.15554](https://arxiv.org/abs/2612.15554), for AI research agents. Its author warns that a commit cannot show whether a result was seen before |
| Same seeds in both worlds | Klein et al. (2024), above |
| Sensitivity plan written in advance | Vaccaro (2026), [arXiv:2606.11217](https://arxiv.org/abs/2606.11217) |
| Second run with the suspected cause switched off, as a fixed step | not found as a step of such a tool, but switching a part off is common practice |

So the honest claim for the tool is "a small, open combination of known practices for agent-based models". Lorig's 2019 book,
*Hypothesis-Driven Simulation Studies*, could not be opened and must be read before even that claim.

**The population size debate.** Vaesen et al. (2016, PNAS) argue that models like Henrich's give a link between population and complexity only under
narrow conditions; Henrich et al. replied the same year. We also copy from the best of a few adults, so reviewers will ask. Read both (search excerpts only so far).

Still to search:

- Harm or death caused by copying errors in a model: one search, nothing found, search again
- Chemistry, cooking and craft studies where the order of steps causes accidents: TO FIND
- Multiple comparisons in simulation studies: TO FIND
- Validation of agent-based models, pattern-oriented modelling: TO FIND
- AI models as agents: known biases and repeatability: TO FIND

## 3. Model (short form)

The full description, in ODD form, is in [MODEL.md](MODEL.md). It was tested: a second program written from that page alone gives the same averages (MODEL.md, section 10).

- **Scale.** 6 valleys, 20 founders each, 1000 years, one-year steps, leader decisions every 10 years.
- **People.** Four traits (curious, careful, kind, bold), an age, and recipes for four crafts (food, healing, shelter, power), up to 10
  levels each.
- **Recipes.** A level has two targets. A recipe is four materials (a, b, c, d) and works when a·b and c·d hit the two targets.
- **Copying.** At age 12 a child copies each craft from the best of 4 adults (10 if the valley teaches). Per pair: 3% order flip, 0.4%
  chance that one material is redrawn at random. In a valley that writes, both are multiplied by 0.25, and writing costs 8% of the food.
- **Accidents.** Someone who carries at least 3 power recipes, one of which does not work, or who fails an experiment at power level 3 or more, can kill people.
- **Leaders.** Explore, teach, trade, raid, write, or settle. A score from traits, hunger and past losses, plus noise, decides.

All rates are assumptions. None is measured.

## 4. Method

### 4.1 One change, two group tables

Joining two materials is a 6x6 table. The control uses Z6 (addition modulo 6), Order World uses S3 (permutations of three things).

| | Z6 | S3 |
|---|---|---|
| Materials | 6 | 6 |
| Pairs that give each result | 6 of 36 | 6 of 36 |
| Chance that a random recipe works | 1/6 x 1/6 = 1/36 | 1/36 |
| Ordered pairs where a·b = b·a | 36 of 36 | 18 of 36 |
| Working recipes broken when both pairs are flipped | none | about 3 in 4 |

The pair counts (rows 2 and 4) are checked by engine tests, and the last row by a test with 4000 random recipes. The 1/36 follows
from row 2. So blind luck is equal, and only the role of order differs. The engine refuses any table where luck is not equal.

### 4.2 Guess first

Each universe carries `guess` (words) and `predict` (measure and direction). The engine refuses to run a universe without them.
It cannot prove *when* they were written. See section 6.

### 4.3 Paired histories

History *i* of the control and of the universe use the same seed *i* (1 to 5000): same target recipes and same founders. For measure
*m* we take the difference in each pair, then

$$\bar d_m = \frac{1}{n}\sum_i d_{m,i}, \qquad \text{interval} = \bar d_m \pm 1.96\, s_m/\sqrt{n}, \qquad n = 5000$$

The pairs are independent of each other, so the interval is valid even if the two histories of a pair drift apart.

### 4.4 Verdict with a floor

Let the floor be 5% of the control mean.

| Guess | right | too small to matter | wrong | unclear |
|---|---|---|---|---|
| `up` (`down` is the mirror) | interval above 0, difference ≥ floor | interval above 0, difference < floor | not above 0, and interval below +floor | the rest |
| `same` | interval inside ±floor | not used | not inside ±floor, and clear of 0 | the rest |

With thousands of pairs almost any difference becomes "significant". The floor stops us from reporting a 1% effect as a discovery.
The 5% is a choice and must be justified or varied.

### 4.5 Cause-off check

When something moves, we name a cause, switch it off in both worlds, and compare again. If the gap stays, the explanation is wrong.
In the example the cause is the order flip (`swap = 0` in both).

### 4.6 Measures

12 per history: `pop`, `peak`, `valleys`, `craft`, `discoveries`, `losses`, `repairs`, `accidents`, `accident_deaths`, `wars`,
`war_deaths`, `scripts`. Only the measure in `predict` gets a verdict.

## 5. Results

**Table 1. Verdicts.** 5000 pairs, 1000 years. Source: `predict` and `metrics` in `results/*.json`.

| Universe | Change | predict | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|---|---|
| Order World * | Z6 to S3 | `losses up` | 49.30 | 49.87 | +0.57 ± 0.37 | +1.2% | too small to matter |
| Order World, no flips | Z6 to S3, `swap = 0` in both | `accident_deaths same` | 66.04 | 65.05 | -0.99 ± 1.81 | -1.5% | right |
| Forgetting World * | no writing | `craft down` | 22.67 | 22.99 | +0.33 ± 0.14 | +1.5% | wrong |
| Long Lives * | life about 4 times longer | `losses down` | 49.30 | 48.51 | -0.79 ± 0.34 | -1.6% | too small to matter |

\* The `predict` line was written after earlier results had been seen. Not a preregistration.

**Table 2. All measures** (differences with 95% interval).

| Measure | Control | Order World | Forgetting World | Long Lives |
|---|---|---|---|---|
| `pop` | 156.27 | +0.54 ± 1.47 | +10.63 ± 1.50 | +110.97 ± 2.10 |
| `peak` | 303.75 | -1.69 ± 1.22 | +1.61 ± 0.63 | +74.54 ± 1.66 |
| `valleys` | 6.00 | 0.00 | 0.00 | 0.00 |
| `craft` | 22.67 | -0.97 ± 0.15 | +0.33 ± 0.14 | +7.68 ± 0.14 |
| `discoveries` | 37.82 | -0.51 ± 0.30 | +0.93 ± 0.27 | +42.04 ± 0.41 |
| `losses` | 49.30 | +0.57 ± 0.37 | +1.19 ± 0.36 | -0.79 ± 0.34 |
| `repairs` | 0.00 | +140.04 ± 1.43 | 0.00 | 0.00 |
| `accidents` | 9.85 | +12.14 ± 0.41 | +3.99 ± 0.24 | +12.58 ± 0.26 |
| `accident_deaths` | 65.50 | +80.00 ± 3.24 | +30.62 ± 2.06 | +113.16 ± 2.46 |
| `wars` | 11.51 | -0.31 ± 0.15 | +0.07 ± 0.15 | -3.64 ± 0.15 |
| `war_deaths` | 80.10 | -3.52 ± 1.20 | +4.11 ± 1.20 | +4.40 ± 1.51 |
| `scripts` | 4.57 | +0.03 ± 0.04 | -4.57 ± 0.03 | +0.23 ± 0.04 |

How to write it up:

- **The guess was not confirmed.** Losses rise by about 1%, under the floor.
- **The large effect was not guessed.** Accident deaths rise by 80.00 per history. Report it as exploratory.
- **The cause check supports the explanation.** Without flips, the accident gap is within ±5%.
- **Forgetting World is a warning about the model.** Without writing, people have slightly *more* craft and more people. The model
  probably makes writing too weak, so no conclusion about writing.
- **Long Lives:** the large changes (`pop`, `craft`, `accident_deaths`) were not guessed and have no cause-off check yet.

### 5.1 Main example: a wrong guess, a named cause, and a test of the cause

This is now the best example for the paper: every guess was committed before its run, on seeds not used before (10001 to 15000).
5000 pairs each. Source: `results/dry-world*.json`.

**Table 3. Droughts four times as often** (`drought` 0.025 to 0.1). Guess in every row: `pop down`.

| World | Soil | Control `pop` | With droughts | Difference (95%) | Change | Verdict | Guess commit |
|---|---|---|---|---|---|---|---|
| Dry World | live | 156.6 | 171.2 | +14.7 ± 1.5 | +9% | wrong | e5f7cb7 |
| no raids | live | 146.1 | 157.1 | +11.0 ± 1.3 | +7.5% | wrong | e5f7cb7 |
| constant soil | 0.5 | 350.0 | 327.8 | -22.2 ± 2.7 | -6.3% | right | 4e4640b |
| constant soil, no raids | 0.5 | 357.7 | 334.1 | -23.6 ± 2.7 | -6.6% | right | 4e4640b |
| constant poor soil | 0.35 | 207.4 | 193.1 | -14.3 ± 1.9 | -6.9% | right | 4e4640b |

- **Order of events:** guess, wrong verdict, first explanation (raids) rejected by a check, second explanation (soil) written down, then tested.
- **Reading:** the sign of the drought effect depends on whether soil can recover. This holds for the model only.
- **Limits:** constant soil also changes the size of the population, so the worlds are not equal in everything else. The soil rates
  (+0.01 in plenty, -0.004 otherwise) are assumptions. Vary them before claiming more. The second set reuses the seeds of the first.
- **To find in the literature:** disturbance or lower harvests that raise a renewable resource and its users later.

### 5.2 Sensitivity: which findings survive other numbers

18 chosen numbers, each at a lower and a higher value (half and double for 15 of them), then 40 random worlds where all change together. Guesses committed
first (73bb543), 1000 pairs per row, seeds 20001 to 21000. Full tables: `docs/SENSITIVITY.md`, source `results/sweeps/*.json`.

| Finding | One at a time | All at once | Guess |
|---|---|---|---|
| Order World, `accident_deaths up` | 37 of 37 (+65% to +221%) | 40 of 40 (+42% to +286%) | right |
| Dry World, `pop up` | 29 of 37 | 24 of 40, clearly reversed in 5 | wrong by one (at least 25) |

- **Order World** is now a planned confirmation on fresh seeds, and the effect grows with the flip rate. This is the strongest candidate for the main claim.
- **Dry World** is conditional: it needs hunger that cuts the population and soil that recovers fast enough. It shows why the sweep belongs in the method.

### 5.3 Main result: harm grows with how much order matters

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

- **Claim:** in this model, copying that sometimes flips two steps causes more accident deaths the more pairs depend on order, and none extra when it cannot flip.
- **Slightly less than a straight line:** the first step adds about 29 deaths, the last about 18. Reason not tested.
- **Expected objection:** "a flip can only do harm where order matters, so the direction is obvious." True. What the model adds is the size, how it bends, that
  it holds over many laws, and that lost knowledge barely moves in Order World while deaths double (section 5). Say this openly in the paper.
- **Not measured here:** lost knowledge at each step. The sweep stores one measure per plan.

**Not evidence, only demonstrations.**

- AI-led pilot: one history of 100 years where an AI model chose for the six leaders. 3 of 6 valleys wrote recipes down
  (`results/ai-pilot.led.json`). There is no control for it, so its guess has no verdict.
- One large world: peak of 99,833,984 people, 200 years, 420 s (`results/planet.json`). One history shows speed, not a result.

## 6. Threats to validity

1. **Guesses after results.** Order World, Forgetting World and Long Lives were explored first (for Forgetting World and Long Lives, 2000 pairs in
   `docs/UNIVERSES.md`), and got their `predict` line later. For the check universe, the files do not show when the guess was written.
2. **Nothing proves the time of a guess.** The first commit contains guesses and results together.
3. **Chosen parameters.** Rates such as the 3% flip or the accident chance are assumptions. The size of the accident effect surely
   depends on them. Not tested.
4. **Twelve measures.** At 95%, 12 measures give on average 0.6 false "clear" results per run if nothing is real. The accident effect is far
   outside this. The small ones (`losses` in Order World) are close to a corrected limit.
5. **Shared control.** All universes use seeds 1 to 5000 and the same control histories, so the comparisons are not independent.
6. **Pairs drift apart.** Founders and targets are the same, but each valley draws numbers in sequence. After the first difference the draws
   no longer match (see Klein et al.). The interval stays valid, but we may gain little precision from pairing. Not measured.
7. **The floor is relative to the control.** When the control is zero (`repairs`), any clear difference passes. Such measures need an absolute floor.
8. **One implementation family.** The Rust engine was written from the Python one, so both can share a wrong rule. A third program, written from the description only, gives the same averages (MODEL.md, section 10), but by an AI of the same family. One small mismatch between
   engine versions (raids and war deaths in Order World, 1 to 2% lower) is not explained.
9. **AI leaders.** The state sent to the AI is meant to hide the law, but accident messages say "wrong order or kind" and repair messages
   say which material goes first. That is a hint. An AI has also read human history.
10. **No outside validity.** The model was never compared with data. It cannot support a claim about real societies.

## 7. Reproducibility

- Engine: Rust, no outside libraries, compiler image pinned by hash, build without network.
- Run: rootless Podman, no network, read-only, about 20 s for 10,000 histories on 4 cores.
- A seed gives the same history for any number of threads (engine test).
- Commands: `./pu run order-world`, `./pu run order-world-no-swap`, `./pu run forgetting`, `./pu run long-lives`.
- The Order World pair was run again on 2026-12-24 after `pu` was rewritten in Rust, with the same means and intervals.
- AI decisions are saved in `minds/`, so an AI-led history replays without the AI.
- Missing: the engine version or commit is not written in the result files. The first Python version is on the branch `python-legacy`.

## 8. What is missing before this is a real paper

| # | Missing | What to do | Must have? |
|---|---|---|---|
| 1 | True preregistration | Done for Dry World, Curious World, and the accident result of Order World (section 5.2) | done |
| 2 | Sensitivity analysis | Done for 18 numbers, one at a time and together (section 5.2). Still open: leader scores, death rates, craft bonuses | mostly done |
| 3 | Multiple comparisons | One main measure per universe, a correction for the others | yes |
| 4 | Related work | First check done (section 2.1). Read the works marked there, in full | yes |
| 5 | Model description | Done, and tested by a rebuild ([MODEL.md](MODEL.md)). Still open: a rebuild by an independent person | done |
| 6 | Model validation | Compare with at least one known pattern (for example population size and skill loss), or say clearly that it is a toy model | yes |
| 7 | New seeds | Accident result repeated on seeds 20001 to 21000 (section 5.2) | done |
| 8 | Fix writing | Forgetting World shows it is too weak. Fix, test, then rerun everything | yes |
| 9 | Other floors | Repeat the verdicts at 2% and 10% | yes |
| 10 | More law tables | Done: 24 laws in six steps (section 5.3) | done |
| 11 | AI-led histories | Only one exists. Many seeds, a rule-led control, hints removed, or leave it out | only if AI stays in the paper |
| 12 | Figures and tables by script | As the research workflow requires | yes |

**Honest view.** Today this is a good tutorial and a tool note. Items 1, 2, 4 and 7 decide if it can be a paper. A natural main claim, if
item 10 works, is: "in this model, harm from copying errors grows with how much order matters". Item 10 now works (section 5.3).
