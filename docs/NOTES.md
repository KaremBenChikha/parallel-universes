# Working notes

> Kept as they were written, with wrong turns and open points. The [paper](order-of-steps.pdf) is the final word where they differ.

Working title: **Change one law: paired simulated worlds with a guess written first**

**Second round, 2026-12-24:** the model got books and every number below was measured again, on fresh seeds, with guesses pushed first (commit 9b070e4). The first round is kept in git tag `model-1`.

**The short paper is written: [order-of-steps.pdf](order-of-steps.pdf)** (2026-12-24). Every number in it comes from `./pu paper`. This page stays as the long working notes.

Status of these notes: outline, not ready to submit. Order follows the research template (introduction, method, results). In the real paper every
number and table must be written by a script from `results/*.json`. The tables of section 5 were made by script from those files, but the script is not in the repository yet.

## Abstract (draft)

"What if" questions about societies are easy to ask and hard to test. We present a small tool that turns such a question into a
test inside a simulated world. Each *universe* is a text file that changes one law of an agent-based model and carries a written,
checkable guess. The tool runs 5000 pairs of 1000-year histories, control and universe with the same seeds, and gives a verdict that
asks for two things: a difference clear of chance at 95%, and a size of at least 5% of the control. A second universe switches the
suspected cause off. As an example, we change how materials combine from the commutative group Z6 to the smallest non-commutative
group S3, while the odds of a blind try stay equal. Copying a recipe sometimes flips the order of two materials. Deaths from accidents rise from 73.2 to 164.1 per history, and the gap
disappears when copying no longer flips the order. Over 24 other laws the deaths rise step by step with the number of pairs where order matters. The increase holds in all 77 variants of the chosen
numbers. Lost crafts barely change (+1.7%). These are statements about the model, not about real societies. The effect on accidents was found in an exploratory first round; the numbers here come from
later runs on fresh seeds, with guesses committed first.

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
| Charbonneau (2015), All innovations are equal, but some more than others, Biological Theory 10, 322-335 | How recipes can be modified. **Names altering the order of actions as one kind of change** | No model and no harm; says simulating such processes is for later work. So the idea of an order change is not ours: cite it as the start | key sections, from the author's site |
| Thompson et al. (2022), [Science 376](https://doi.org/10.1126/science.abn0915) | People pass on sorting algorithms; complex ones survive only when learners choose whom to learn from | No world without order, no harm | main text |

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

**Considered and dropped as the main paper: testing whether AI (or people) can predict what changing one law does (searched 2026-12-24).** The broad idea is taken. Read through
helper reports, not by us in full:

| Work | What it already does |
|---|---|
| Li et al. (October 2026), CivWorldBench, [arXiv:2610.16450](https://arxiv.org/abs/2610.16450) | 475 Freeciv worlds, 11 AI models. Scores the predicted sign and size of the effect of an edit against paired runs. A second set of worlds uses other rulesets. For size, no model beats "no effect" in the main setting |
| Lee et al. (November 2026), ForecastBench-Sim, [arXiv:2611.35160](https://arxiv.org/abs/2611.35160) | 24 AI models, 3 simulators, 1000 replays per snapshot, one of them an agent-based disease model with vaccination. Names hidden simulator rules as future work |
| Lee et al. (June 2026), first version, [arXiv:2606.18686](https://arxiv.org/abs/2606.18686) | Freeciv only, two pilot interventions, 10 human forecasters |
| Zhang (June 2026), [arXiv:2607.00276](https://arxiv.org/abs/2607.00276) | Physics questions in worlds with other laws, answers by formula, not by simulation |
| IARPA FOCUS (2017), [program page](https://www.iarpa.gov/research-programs/focus) | Hundreds of people predicted outcomes in complex simulations, to study counterfactual forecasts. Accuracy results not found |

What we did not find: one named law changed in an invented society, with the forecaster also asked *why*, and the why checked by switching the cause off. That is a small gap, good for a
paragraph of future work, not for the main claim.

**The population size debate.** Vaesen et al. (2016, PNAS) argue that models like Henrich's give a link between population and complexity only under
narrow conditions; Henrich et al. replied the same year. Read: Vaesen et al. (key sections). They find no evidence that ancient people copied the best person around. Tested here with `best = off` ([SENSITIVITY.md](SENSITIVITY.md), Copy Anybody). Henrich's reply: not read.

Still to search:

- Harm or death caused by copying errors in a model: one search, nothing found, search again
- Order of steps in real accidents: found two university safety notes, [Victoria 2020](https://www.uvic.ca/ohse/_assets/docs/lab-safety-folder/lab-safety-alert-chemical-explosion.pdf) (acid onto solids, explosion) and [Akron 2017](https://uakron.edu/polymer/documents/LessonsLearned-1117-2.pdf) (wrong acid; lesson names the order). Neither is a copying error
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
- **Books.** A valley that writes keeps a book per craft with its best recipes. A child learns from the book when it is better than the adults met, so a craft can come back after its last expert dies.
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

All runs of the second round: 5000 pairs of 1000 years, seeds 50001 to 55000, guesses committed first (9b070e4). The guesses are repetitions: the first round had already shown the direction of each effect.

**Table 1. Verdicts.** Source: `predict` and `metrics` in `results/*.json`.

| Universe | Change | predict | Control | Universe | Difference (95%) | Change | Verdict |
|---|---|---|---|---|---|---|---|
| Order World | Z6 to S3 | `accident_deaths up` | 73.20 | 164.12 | +90.93 ± 3.47 | +124.2% | right |
| Order World | Z6 to S3 | `losses up` | 43.02 | 43.75 | +0.74 ± 0.32 | +1.7% | too small to matter |
| Order World, no flips | Z6 to S3, `swap = 0` in both | `accident_deaths same` | 72.76 | 72.56 | -0.19 ± 1.88 | -0.3% | right |
| Forgetting World | no writing | `craft down` | 24.70 | 22.96 | -1.74 ± 0.15 | -7.0% | right |
| Long Lives | life about 4 times longer | `craft up` | 24.70 | 34.55 | +9.86 ± 0.16 | +39.9% | right |
| Long Lives | life about 4 times longer | `losses down` | 43.02 | 37.16 | -5.86 ± 0.29 | -13.6% | right |

**Table 2. All measures** (differences with 95% interval).

| Measure | Control | Order World | Forgetting World | Long Lives |
|---|---|---|---|---|
| `pop` | 161.65 | -0.12 ± 1.54 | +5.95 ± 1.51 | +117.78 ± 2.17 |
| `peak` | 303.85 | -0.71 ± 1.23 | +1.36 ± 0.64 | +90.05 ± 1.82 |
| `valleys` | 6.00 | +0.00 ± 0.00 | +0.00 ± 0.00 | +0.00 ± 0.00 |
| `craft` | 24.70 | -0.93 ± 0.17 | -1.74 ± 0.15 | +9.86 ± 0.16 |
| `discoveries` | 38.20 | -0.31 ± 0.31 | +0.51 ± 0.28 | +43.91 ± 0.42 |
| `losses` | 43.02 | +0.74 ± 0.32 | +7.35 ± 0.34 | -5.86 ± 0.29 |
| `repairs` | 0.00 | +147.31 ± 1.45 | +0.00 ± 0.00 | +0.00 ± 0.00 |
| `accidents` | 10.56 | +13.11 ± 0.42 | +3.27 ± 0.24 | +13.97 ± 0.26 |
| `accident_deaths` | 73.20 | +90.93 ± 3.47 | +22.56 ± 2.09 | +139.41 ± 2.69 |
| `wars` | 11.82 | -0.29 ± 0.15 | -0.26 ± 0.15 | -3.56 ± 0.15 |
| `war_deaths` | 85.26 | -3.69 ± 1.26 | -0.99 ± 1.21 | +8.40 ± 1.65 |
| `scripts` | 4.59 | +0.11 ± 0.04 | -4.59 ± 0.03 | +0.28 ± 0.04 |

- **Order World.** Accident deaths more than double. Lost crafts rise by 1.7%, under the floor. In the first round the guess was about lost crafts, and the accidents were the surprise.
- **The cause check supports the explanation.** Without flips, the accident gap is within ±5%.
- **Forgetting World.** Without writing, people know less in the end and lose more crafts. In the first round writing did not help, because it stored nothing; books were added for that reason, so this
  is a check of the new rule, not a discovery ([SENSITIVITY.md](SENSITIVITY.md)). Writing still costs people: without it there are 3.7% more.
- **Long Lives.** People know more (right). Lost crafts fall by 13.6%, more than I expected: my words said "too small to matter", as in the first round (-1.6%). Books may be the reason. Not tested.
- **Curious World** (5 times as many experiments): discoveries 38.2 to 142.4, accident deaths 73.2 to 373.9, both guessed. With no wrong materials the deaths still rise
  (44.0 to 244.9). Knowledge reaches the maximum of 40, so the model cannot show how far it would go.

### 5.1 Main example of the method: a wrong guess, a named cause, and a test of the cause

First round: we guessed that droughts four times as often (`drought` 0.025 to 0.1) bring fewer people. **Wrong:** there were 9% more. First explanation, raids: rejected by a run without raids.
Second explanation, soil that recovers while there are fewer people: written down (4e4640b), then tested with constant soil, and right. Second round, with books and fresh seeds:

**Table 3. Droughts four times as often.** Source: `results/dry-world*.json`.

| World | Soil | Control `pop` | With droughts | Difference (95%) | Change | predict | Verdict |
|---|---|---|---|---|---|---|---|
| Dry World | live | 161.7 | 175.0 | +13.4 ± 1.6 | +8.3% | `pop up` | right |
| no raids | live | 149.8 | 161.2 | +11.4 ± 1.4 | +7.6% | `pop up` | right |
| constant soil | 0.5 | 377.2 | 349.5 | -27.7 ± 2.9 | -7.4% | `pop down` | right |
| constant soil, no raids | 0.5 | 385.2 | 358.9 | -26.3 ± 2.9 | -6.8% | `pop down` | right |
| constant poor soil | 0.35 | 216.7 | 201.0 | -15.6 ± 2.0 | -7.2% | `pop down` | right |

- **Reading:** the sign of the drought effect depends on whether soil can recover. This holds for the model only.
- **Limits:** constant soil also changes the size of the population, so the worlds are not equal in everything else. The soil rates
  (+0.01 in plenty, -0.004 otherwise) are assumptions, varied in section 5.2.
- **To find in the literature:** disturbance or lower harvests that raise a renewable resource and its users later.

### 5.2 Sensitivity: which findings survive other numbers

18 chosen numbers, each at a lower and a higher value (half and double for 15 of them), then 40 random worlds where all change together. 1000 pairs per row, seeds 60001 to 61000.
Full tables: `docs/SENSITIVITY.md`, source `results/sweeps/*.json`.

| Finding | One at a time | All at once | Guess |
|---|---|---|---|
| Order World, `accident_deaths up` | 37 of 37 (+66% to +200%) | 40 of 40 (+38% to +269%) | at least 75 of 77: right |
| Dry World, `pop up` | 28 of 37 | 22 of 40, clearly reversed in 5 | 45 to 61 of 77: right |

- **Order World** holds everywhere, in both rounds, and the effect grows with the flip rate. This is the main claim.
- **Dry World** is conditional: it needs hunger that cuts the population and soil that recovers fast enough. It shows why the sweep belongs in the method.

### 5.3 Main result: harm grows with how much order matters

24 random laws in six steps, 2000 pairs per law, seeds 70001 to 72000. In every law each row and column of the table holds all six materials
once, so blind luck and the harm of one wrong material are equal. The same five guesses as in the first round. Source:
`results/sweeps/order-steps.json`. Measure: accident deaths.

| Pairs where order matters | Control | Mean of 4 laws | Lowest to highest law | Change | Verdict "right" |
|---|---|---|---|---|---|
| 0 of 36 | 72.6 | 71.5 | 70.3 to 72.4 | -2% | 0 of 4 |
| 6 of 36 | 72.6 | 105.1 | 103.4 to 106.7 | +45% | 4 of 4 |
| 12 of 36 | 72.6 | 133.1 | 130.3 to 135.4 | +83% | 4 of 4 |
| 18 of 36 | 72.6 | 165.0 | 160.7 to 169.9 | +127% | 4 of 4 |
| 24 of 36 | 72.6 | 187.3 | 184.7 to 192.2 | +158% | 4 of 4 |
| 30 of 36 | 72.6 | 211.5 | 209.3 to 212.6 | +191% | 4 of 4 |
| 30 of 36, no flips when copying | 71.7 | 71.5 | 70.7 to 72.8 | -0% | 0 of 4 |

All five guesses were right, in both rounds: the mean rises at every step; all 20 laws from 6 up get "right"; no law at 0 does; Order World's own law (18 of 36, 157.8)
lies between steps 12 and 24; without flips, no law at 30 gets "right". The laws of one step never overlap with those of the next.

- **Claim:** in this model, copying that sometimes flips two steps causes more accident deaths the more pairs depend on order, and none extra when it cannot flip.
- **Slightly less than a straight line:** the first step adds about 34 deaths, the last about 24. Reason not tested.
- **Expected objection:** "a flip can only do harm where order matters, so the direction is obvious." True. What the model adds is the size, how it bends, that
  it holds over many laws, and that lost knowledge barely moves in Order World while deaths double (section 5). Say this openly in the paper.
- **Not measured here:** lost knowledge at each step. The sweep stores one measure per plan.

**Not evidence, only demonstrations.**

- AI-led pilot: one history of 100 years where an AI model chose for the six leaders. 3 of 6 valleys wrote recipes down
  (`results/ai-pilot.led.json`). There is no control for it, so its guess has no verdict.
- One large world: peak of 99,833,984 people, 200 years, 420 s (`results/planet.json`). One history shows speed, not a result.

## 6. Threats to validity

1. **Guesses that repeat known results.** The second round has guesses committed first and fresh seeds, but the direction of every effect was known from the first round. It confirms; it does not discover.
2. **A model changed after results.** Books were added because writing did not help. All results were then repeated, and the first round is kept in git tag `model-1`.
3. **Chosen parameters.** Rates such as the 3% flip or the accident chance are assumptions. Section 5.2 varies 18 of them. Leader scores, death rates by age and craft bonuses were not varied.
4. **Twelve measures.** At 95%, 12 measures give on average 0.6 false "clear" results per run if nothing is real. The accident effect is far
   outside this. The small ones (`losses` in Order World) are close to a corrected limit.
5. **Shared control.** The universes of section 5 use seeds 50001 to 55000 and most share the same control histories, so the comparisons are not independent.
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
| 3 | Multiple comparisons | Done: Bonferroni over all 207 judged guesses (`./pu paper`) | done |
| 4 | Related work | First check done (section 2.1). Read the works marked there, in full | yes |
| 5 | Model description | Done, and tested by a rebuild ([MODEL.md](MODEL.md)). Still open: a rebuild by an independent person | done |
| 6 | Model validation | Compare with at least one known pattern (for example population size and skill loss), or say clearly that it is a toy model | yes |
| 7 | New seeds | All results repeated on fresh seeds (section 5) | done |
| 8 | Fix writing | Done: books, tests, everything repeated on fresh seeds (section 5) | done |
| 9 | Other floors | Done at 2%, 5% and 10%. Order World passes all; "no flips: same" fails at 2% and, with the strict interval, at 5% | done |
| 10 | More law tables | Done: 24 laws in six steps (section 5.3) | done |
| 11 | AI-led histories | Only one exists. Many seeds, a rule-led control, hints removed, or leave it out | only if AI stays in the paper |
| 12 | Figures and tables by script | Done: `./pu paper` writes `paper/auto/` | done |

**Honest view.** Today this is a good tutorial and a tool note. Items 1, 2, 4 and 7 decide if it can be a paper. A natural main claim, if
item 10 works, is: "in this model, harm from copying errors grows with how much order matters". Item 10 now works (section 5.3).
