# Tutorial: test your own "what if"

You will change one rule of a simulated world, guess what happens, and let the program judge the guess. A run takes about half a minute on 3 free cores.
First build the program: see "Try it" in the [README](../README.md).

The example is real: both guesses were saved in git before the runs, on seeds nobody had used.

## 1. One idea, one change

> What if each valley could only deal with its nearest neighbour?

The normal world has six valleys, and each can trade with, raid or settle any of the other five. We cut that to one.

## 2. Write the file, with your guess

```
./pu new lonely-valleys
```

This creates `universes/lonely-valleys.txt`. Fill it in:

```
name = Lonely Valleys
change = each valley can only trade with, raid or settle its nearest neighbour, not all five others
guess = less knowledge at the end, because good recipes travel less
neighbours = 1
predict = craft down
first_seed = 100001
```

- `neighbours = 1` is the only change. Everything you do not write keeps its normal value. All settings are in [WRITER.md](WRITER.md).
- `guess` is for people. `predict` is what the program checks: a measure, then `up`, `down` or `same`.
- `first_seed` picks fresh random histories.

The measures you will use most:

| Measure | Meaning |
|---|---|
| `pop` | people alive at the end |
| `craft` | how much a valley knows at the end, from 0 to 40 |
| `losses` | how many times a valley lost some knowledge |
| `accident_deaths` | people killed in accidents |

## 3. Save the guess, then check the file

```
git add universes/lonely-valleys.txt
git commit -m "Lonely Valleys: my guess, before any run"
./pu check lonely-valleys
```

```
ok: Lonely Valleys against control (the law is a group)
```

The result file will name this commit. Do not change the guess afterwards, even if it turns out wrong.

## 4. Run it

```
./pu run lonely-valleys
```

The program plays 5000 histories of 1000 years in the normal world, and 5000 in yours, starting from the same people and the same recipes. Part of the answer:

| Measure | Normal | Lonely Valleys | Difference (95%) | Change |
|---|---|---|---|---|
| **`craft`** | **24.73** | **19.02** | **-5.71 ± 0.15** | **-23%** |
| `pop` | 161.87 | 147.97 | -13.90 ± 1.42 | -9% |
| `losses` | 43.00 | 32.97 | -10.03 ± 0.29 | -23% |
| `accident_deaths` | 73.49 | 45.12 | -28.37 ± 1.59 | -39% |

```
guess: craft down -> right
```

## 5. Read the verdict

The program asks two questions. Is the difference clear of chance? Is it at least 5% of the normal value? Here both answers are yes.

| Verdict | Meaning |
|---|---|
| right | it moved as you said, clearly, and by enough |
| too small to matter | it moved as you said, but by less than 5% |
| wrong | it did not move your way by 5% or more |
| unclear | the run cannot tell; use more pairs, for example `./pu run lonely-valleys 20000` |

For a guess of `same`, "right" means the whole interval is within 5% of zero.

**Only `craft` was a guess.** The rest is something you noticed. For example, lonely valleys have fewer accident deaths. Maybe people there know too little to be dangerous, but we did not
predict or test that. To claim it, write it as a new guess and run it on new seeds.

## 6. Try to prove yourself wrong

My reason was "recipes travel less". But another thing changed too: whom a valley can raid. So switch raids off **in both worlds** and look again.

`universes/lonely-valleys-no-war.txt`:

```
name = Lonely Valleys, no raids
change = check: raids switched off in both worlds
guess = still less knowledge, so raids are not the reason
neighbours = 1
war = off
control = control-no-war
predict = craft down
first_seed = 100001
```

`control = control-no-war` is the normal world without raids. Between these two worlds, `neighbours` is again the only difference. Commit, then:

```
./pu run lonely-valleys-no-war
```

| Measure | Normal, no raids | Lonely, no raids | Difference (95%) | Change |
|---|---|---|---|---|
| **`craft`** | **24.19** | **18.87** | **-5.32 ± 0.15** | **-22%** |

```
guess: craft down -> right
```

## 7. Say only what you know

- **Yes:** in this model, valleys that deal with only one neighbour know about 23% less after 1000 years.
- **Yes:** raids are not the main reason. The gap stays almost the same without them.
- **Not proven:** that trade is the reason. It is the likely one, but there is no switch for trade, so we could not turn it off. That would need a small change in the engine.
- **No:** "isolated societies know less". The rules and rates are chosen, not measured. This is about the model.

## 8. Your turn

1. One idea, one changed setting.
2. Write the guess and commit it before any run, also before a small one.
3. Run it, and read the verdict of your guess first.
4. Look for another explanation, switch it off in both worlds, and run again.
5. Write down what you did not prove.

If your idea needs something the model does not have (money, religion, lies), the program refuses the file. That needs new code first.
