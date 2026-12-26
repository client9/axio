# Experiment 09 results — The loop on a better search

[Protocol](experiment-09.md) · [Experiment 08 results](experiment-08-results.md) · [Roadmap](ROADMAP.md)

**Choosing is still the bottleneck.** Keeping random blocks did worse than keeping nothing in 19 of 20 arms and tied in the other. Hand-picked blocks beat every random arm by a wide margin.

The protocol, code and settings were committed in `2479ea0` before the run.

## Result

| Question | Needed | Found | Answer |
|---|---|---|---|
| Does keeping help? | At least 15 of 20 random arms above no keeping | 0 of 20 | **No** |
| Does choosing matter? | Hand-picked above at least 19 of 20 random arms | 20 of 20 | **Yes** |

| Arm, 1,200,000 units each | Landmarks of 15 | Basic of 13 | Fresh of 6 | Stalls at round |
|---|---:|---:|---:|---:|
| Hand-picked | 9 | 13 | 0 | Still climbing |
| No keeping | 2 | 12 | 0 | — |
| Random, 19 arms | 1 | 10 or 12 | 0 | 2 or 3 |
| Random, seed 9110 | 2 | 10 | 0 | 2 |

This is the third row of the protocol's table and matches the prediction. Hand-picked and no keeping were already known from calibration. The 20 random arms were not.

## What random keeping did

**It almost never led anywhere.** Every arm found floor of half in round 1, before it had kept anything. After that, 100 rounds with random blocks produced one more landmark: seed 9110 reached minimum in round 5.

**It made the search shallower.** Averages over the random arms:

| Round | Highest completed cost | Distinct functions | Definitions that failed |
|---:|---:|---:|---:|
| 1 | 13.0 | 17,361 | 23 |
| 2 | 11.8 | 24,861 | 1,510 |
| 4 | 10.1 | 26,791 | 3,107 |
| 6 | 9.4 | 44,861 | 5,447 |

Each block adds options to every later step. The search found more distinct functions and fewer interesting ones. Hand-picked paid a similar price, falling from 13 to 10, but its blocks led somewhere.

## What good choices are worth

| Search | Landmarks | Effort |
|---|---:|---:|
| Hand-picked blocks | 9 | 1,200,000 |
| No keeping, this experiment | 2 | 1,200,000 |
| No keeping, Experiment 08 | 7 | 20,000,000 |

Good blocks reached more than the deeper search did with about 17 times the effort. The Experiment 08 search did not have the work fix, so this comparison is approximate.

The better search also helped good choices. Hand-picked reached 7 landmarks in Experiment 07 and 9 here, adding equality and absolute difference. Effort is counted differently in the two.

## Limits

- **Hand-picked uses human knowledge**, and its list was written with these landmarks in mind. It shows what good choices could do. It does not show that a machine can make them.
- The landmark list has now been used four times.
- No arm reached a fresh function, so they say nothing about progress outside the list.
- One budget, one round count and one pool of 2,000 candidates were tested. Random blocks might do better from a smaller pool of cheap functions.
- Matches agree on a finite range and are not proofs.

## Checks

All finished before any outcome was read. A second full run matched byte for byte. The separate Python evaluator confirmed all 261 matches. Of 489 copies rechecked on 0–20 for the 210 kept functions, none was wrong and 40 were not settled because fuel ran out. Before the freeze, 160 tests and Clippy passed. Two runs side by side took under three minutes.

## Next decision

[The study](experiment-09-study.md) proposed below has been run. No measure held up well enough to test.

Three things are now established for this language.

1. Removing repeats goes further by itself, but each step deeper costs several times more.
2. Good blocks go much further for much less.
3. Random blocks do not work, and Experiment 07's rules did not either.

So the open problem is a **rule that chooses well without human names**. Experiment 07's rules were judged on candidates that were mostly repeats, but Experiment 07's study also warned that some useful blocks pay off only two steps later. I would not go straight to another frozen rule.

The next step should be an exploratory study on this search. For each candidate, measure what it leads to one and two rounds later, then compare name-free measures against that on several different rounds. A measure that works on only one round, as happened last time, should be dropped. If one holds up, freeze it and test it in the second language, which is still unused.
