# Universe catalogue

One card per universe. Fill the card before running it, so the guess is on record.

**Card:** the one change / the control / the guess / what we count / the check that could prove us wrong / result.

| # | Universe | The one change | Control | Question | State |
|---|---|---|---|---|---|
| 1 | Order World | joining matter is not abelian | Z6 | does knowledge survive? | done with rule-based people |
| 2 | Order World, AI leaders | the six leaders are an AI model | universe 1 | do they notice the law, write earlier? | next |
| 3 | No gods | no shared belief, ritual or sacred authority can form | same world where they can | do groups still cooperate past ~150 people? | idea |
| 4 | Forgetting World | nothing can be written, ever | writing allowed | how much knowledge can heads hold? | done: people know less, once writing has books |
| 5 | Leaky World | energy is not conserved: fires slowly grow | normal fire | does plenty bring peace or accidents? | idea |
| 6 | Long Lives | people live about 4 times longer | normal lives | fewer lost crafts, or frozen ideas? | done: 14% fewer lost crafts |
| 7 | No Lies | everyone can see a false statement | lies possible | what happens to trade and war? | idea |

Universe 3 needs care: an AI model has read our whole history, religion included, so telling it "there is no
religion" tests its imagination, not the world. Belief has to be a mechanism in the simulator that is on or off.
The same goes for every historical "what if": it can suggest stories, not prove what would have happened.

## Results of 4 and 6 (Rust, 2000 pairs, 2026-12-23)

- **Forgetting World.** Guess: knowledge stops lower. Wrong: craft level 22.6 vs 22.9, and 10 *more* people. Accident
  deaths 65 vs 95. Reading: in this model scribes cost 8% of the food and give little back, so writing is probably
  too weak here. Fix the model before saying anything about writing.
- **Long Lives.** Guess: fewer crafts forgotten. Barely (49.5 vs 48.5). What moved: craft level 22.6 vs 30.4, people 157
  vs 268, wars 11.6 vs 8.0, accident deaths 65 vs 177.

## Dry World and Curious World (5000 pairs, seeds 10001 to 15000, 2026-12-24)

First guesses saved before the run (commit e5f7cb7).

- **Dry World.** Guess: fewer people, more raids. Raids went up (11.6 to 13.7). People went **up** too (156.6 to 171.2), so that
  guess was wrong. Without raids the same happens (146.1 to 157.1), so raids are not the reason.
  Reason, tested the same day (guesses saved first, commit 4e4640b): dry years cut the population for a while and the soil
  recovers. With soil held constant in both worlds (`soil = 0.5`), droughts bring **fewer** people: 350.0 to 327.8 (-6%).
  Same without raids (357.7 to 334.1, -7%) and with poorer soil (`soil = 0.35`, 207.4 to 193.1, -7%). Raids still go up.
  So the surprise comes from one rule we chose: soil gains 0.01 in a year of plenty (food 10% above need) and loses 0.004 in
  any other year. Other rates could give another answer. Not tested.
- **Curious World.** Both guesses right: discoveries 37.7 to 156.2, accident deaths 64.9 to 402.7. The check with no wrong
  materials still shows it (39.5 to 284.3), so failed experiments kill by themselves. Craft knowledge reaches the maximum of 40,
  so the model cannot show how far it would really go.

## Second round, with books (5000 pairs, seeds 50001 to 55000, 2026-12-24)

The sections above are the first round (git tag `model-1`). Then valleys that write got books, and every universe was run again.
Current numbers: README, and section 5 of `docs/draft/PAPER.md`.
