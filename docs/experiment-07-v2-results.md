# Experiment 07 v2 results — Does making hard things easy lead anywhere?

[Protocol](experiment-07-v2.md) · [Version 1 results](experiment-07-results.md) · [Roadmap](ROADMAP.md)

**The new rule stalls too.** Shortening reached no landmarks, beat none of the 20 random arms and did not beat a plain search of equal effort. Hand-picked blocks, chosen from the same candidates, reached 7 of 15 and were still climbing at round 6. The candidates were good enough. The rule chose badly.

The protocol, code and settings were committed in `51ea30e` before the run.

## Result

| Condition | Needed | Found | Met |
|---|---|---|---|
| Enough landmarks | At least 3 | 0 | **No** |
| Beats random | At least 19 of 20 arms | 0 arms | **No** |
| Beats a plain search of equal effort | More than 1 | 0 | **No** |

| Arm | Landmarks of 15 | Basic of 13 | Stalls at round |
|---|---:|---:|---:|
| Shortening | 0 | 9 | 2 |
| New reach | 0 | 9 | 2 |
| Random, 20 arms | 0 in 15 arms, 1 in three, 2 in two | 9 or 10 | 2 to 4 |
| No keeping, 20,456,476 definitions | 1 | 11 | — |
| Hand-picked | 7 | 13 | Still climbing |

In the protocol's table this is "fails, while hand-picked still climbs": **shortening known functions is not enough to choose well**. The second language was reserved for a success, so it was not run and remains unused.

## Why it failed

This section was examined after the outcome and is exploratory.

**Most targets are dull, so dull blocks win.** Call a function *straight-line* if it is a constant plus fixed multiples of its inputs whenever no input is zero. It may do anything at zero. In round 1, 387 of 579 targets are straight-line, or 67%. The share stays between 64% and 81% in later rounds. A block that makes many of these cheap is another function of the same kind.

All ten functions that shortening kept are straight-line. Two of the ten hand-picked blocks are.

**Useful blocks scored poorly in round 1.** There were 1,096 candidates, and the winner reached 85 targets.

| Function | Targets reached | Rank |
|---|---:|---:|
| Addition | 36 | 296 |
| Zero test | 24 | 495 |
| Predecessor | 11 | 811 |
| Multiplication | 4 | 991 |
| Truncated subtraction | 3 | 1,009 |

I had predicted that shortening would choose sensible blocks in round 1, because Experiment 02 favored predecessor and addition under a related measure. That was wrong. Experiment 02 compared only 35 cheap functions. Here the odd selectors found at higher cost do better.

**Fixing the targets beforehand did not help.** It stopped a candidate from scoring with its own variations, as intended. But the targets already contained the variations of everything else. New reach failed as predicted.

**More budget did not restart the climb.** The follow-up at four times the budget added squares, which the no-keeping search also reaches.

## What two versions have shown

| Version | What the rule rewards | What it kept |
|---|---|---|
| 1, laws | Functions with many provable equations | Nearly constant functions |
| 2, shortening | Functions that make many others cheap | Straight-line functions with odd cases at zero |

Both rules count how many, and most of what Axio generates is dull. **Any rule that counts everything equally will favor whatever is most common.** Useful blocks such as truncated subtraction are rare and lead to rare things.

This does not show that no name-free rule can work. It does suggest that a better rule must weigh what is reached, not just count it.

- The outcome still depends on a human list of 28 functions.
- Matches agree on a finite range and are not proofs.
- This was the second attempt on one language and one list.

## Checks

All finished before any outcome was read. The Python evaluator confirmed 246 matches. A second Python program rebuilt all ten winning trials and agreed with every score. A second full run matched byte for byte. One run takes under two minutes on ten cores.

```sh
cargo run --locked --release --offline --bin experiment07v2 -- run run-07v2
python3 -I scripts/verify07.py run-07v2
python3 -I scripts/verify07v2.py run-07v2
```

## Next decision

[The study](experiment-07-study.md) proposed below has been run. Its best measure failed on the next round.

I would not freeze a third rule straight away. Two rules chosen by argument have failed for the same reason, and that reason was visible in round 1 alone.

A cheaper step is an openly exploratory study of round 1. Compare many name-free measures by where they rank the blocks that hand-picked used. Measures that weigh rarity are the natural place to start, for example by giving less credit for a target that many candidates can reach. The study would produce a hypothesis and no claim. The unused language could then test one chosen measure properly.
