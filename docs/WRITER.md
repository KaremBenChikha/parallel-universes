# Universe writer

A universe is one text file in `universes/`. The writer (Karem, or Claude in a normal session) turns an idea into
that file. The engine refuses anything it does not simulate, so a writer cannot invent a rule that has no effect.

## Steps

1. Idea in one sentence: what single thing is different?
2. `./pu new NAME`, change **one** setting, write `change`, `guess` and `predict` **before** running.
   `predict` is the checkable guess: `metric up`, `metric down` or `metric same`, comma separated.
   Metrics: pop, peak, valleys, craft, discoveries, losses, repairs, accidents, accident_deaths, wars, war_deaths, scripts.
3. Commit the file, then `./pu check NAME` and `./pu run NAME`. The result then records the commit, which proves the guess came first.
4. If something moved, write a second universe that switches the suspected cause off (`control = ...` names what it is
   compared with), and run that too.
5. Say what the model may be getting wrong. Never edit the guess after the run.

If the idea needs a rule the engine lacks (belief, lies, trade goods), say so and list the rule. That is engine work
with its own test, not a text file. Do not fake it with an existing number.

## Settings

| Key | Range | Control | Meaning |
|---|---|---|---|
| `law` | `abelian`, `ordered`, or 36 digits 0-5 | abelian | 6x6 joining table; each result must appear 6 times |
| `swap`, `substitute` | 0 to 1 | 0.03, 0.004 | copying mistakes: order flipped, wrong material |
| `writing`, `war` | on, off | on | whether scribes or raids can exist |
| `books` | on, off | on | a valley that writes keeps its best recipes; children can learn from them when no adult knows more |
| `best` | on, off | on | children copy the best adult they meet; off: one random adult |
| `script_factor`, `script_cost` | 0 to 1, 0 to 0.9 | 0.25, 0.08 | mistakes left with writing; food it costs |
| `experiment` | 0 to 0.15 | 0.01 | how often people try something new |
| `lifespan` | 0.5 to 20 | 1 | 4 = lives about four times longer, same number of children |
| `drought` | 0 to 1 | 0.025 | chance per year |
| `soil` | `live`, or 0.2 to 1 | `live` | `live`: soil wears out and recovers. A number: it stays there |
| `accident_chance` | 0 to 10 | 1 | times the normal chance that failing power work ends in an accident |
| `accident_size` | 1 to 20 | 3 | an accident kills 1 to this many times the power level |
| `soil_gain` | 0 to 1 | 0.01 | soil gained in a year of plenty |
| `soil_loss` | 0 to 1 | 0.004 | soil lost in any other year |
| `soil_plenty` | 0.5 to 3 | 1.1 | a year of plenty: food is at least this many times the need |
| `drought_harvest` | 0 to 1 | 0.6 | harvest left in a dry year |
| `hunger_death` | 0 to 1 | 0.22 | extra chance to die when there is no food at all |
| `births` | 0.01 to 1 | 0.15 | chance of a child per adult and year when fed |
| `repair` | 0 to 1 | 0.15 | chance that a very careful person tries to repair a failing recipe |
| `valleys`, `founders`, `land` | see `spec.rs` | 6, 20, 40 | size of the world |
| `first_seed` | 1 or more | 1 | first of the paired histories. Use seeds nobody has looked at to confirm something you noticed |
| `control` | a file name | control | what it is compared with |
| `neighbours` | 1 to 50 | 5 | nearest valleys a leader can trade with, raid or settle |
| `years`, `council` | up to 100000, 1000 | 1000, 10 | length; years between decisions |
