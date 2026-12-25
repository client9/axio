# Experiment 09 — The loop on a better search

**Frozen protocol. The fix passes its safety check and the loop is calibrated. Seeds 9100 to 9119 had not run when this was committed** · [Results](experiment-09-results.md) · [Roadmap](ROADMAP.md) · [Experiment 08 results](experiment-08-results.md) · [Experiment 07 v2 results](experiment-07-v2-results.md)

If Axio searches without repeats, does keeping building blocks help, and does it matter which ones are kept?

Every number below is a design choice or a prediction unless labelled as measured. Any change after the freeze needs a new version.

## Why this question

Two results have not been put together.

- **Experiment 07:** hand-picked blocks climbed to 7 landmarks. Random blocks and every automatic rule stalled.
- **Experiment 08:** searching without repeats reached 7 landmarks with no blocks at all, but needed 9,354,293 units to get there.

The loop in Experiment 07 ran on the wasteful search. Perhaps random blocks failed because the candidates were poor and the rounds were shallow. This experiment runs the same loop on the better search. It tests **no automatic rule**. It first asks whether a rule is needed.

## Part 1: fix the lost functions

**Measured in Experiment 08:** the merged search lost exponentiation. `x·y` and `y·x` have the same value, so it kept the first. Exponentiation built on that one needs about 130 times more fuel and was discarded.

**The fix.** When two copies have the same value and the same cost, keep the one that takes less work to run. Ties keep the first.

**Work** is total fuel. For a function it covers all test inputs. For an expression it covers only the test points where the last variable is the largest. In a recursion step the last variable is the running result, which usually outgrows the others.

This is safe for cost. A copy is only replaced by one of equal cost, before anything has been built on either. A copy with higher cost never replaces a cheaper one, even if it runs faster. Some functions may still be lost for that reason.

Count work in the experiment's own evaluator. Leave `src/` and Experiment 08 unchanged.

### Is the fix good enough?

Compare the fixed search with two searches from Experiment 08, each run to 20,000,000 units: plain, and functions only. Together they include exponentiation and reach part of cost 15.

The fix passes if the fixed search meets both.

1. It reaches at least 99% of each search's functions at no higher cost, by Experiment 08's comparison.
2. It reaches exponentiation.

List every function that is missed. If it fails, revise the fix before going on. Exponentiation is a basic function and not a landmark, so this reveals nothing about the result.

### Safety results

**Measured.** The fix passes. All searches ran to 20,000,000 units.

| Compared with | Functions | Differ by fuel only | Lost | Kept |
|---|---:|---:|---:|---:|
| Functions only | 34,867 | 330 | 2 | 99.99% |
| Plain | 18,557 | 163 | 1 | 99.99% |

- Exponentiation is reached at cost 15.
- The lost functions have cost 14 or 15. They were not examined further.
- The fix replaced 78,618 copies. Definitions that failed fell from 30,054 to 29,300, so most failures remain.
- With the fix off, the search repeats Experiment 08's counts exactly.

**The first version of the fix failed.** It counted work on all test points. Those treat every variable alike, so `x·y` and `y·x` looked equally expensive and exponentiation stayed lost. That is why work now counts only points where the last variable is the largest. This was changed after seeing one basic function fail, so exponentiation alone is weak evidence that the fix is general.

## Part 2: the loop

Six rounds. Each round runs the fixed search for 200,000 units, then keeps two functions. A kept function costs 1 in later rounds, as in Experiment 07.

| Arm | How it chooses | Runs |
|---|---|---:|
| Random | Two at random from the candidates | 20 |
| Hand-picked | The Experiment 07 list, in the same order, from the same candidates | 1 |
| No keeping | One search with 1,200,000 units, the total of the six rounds | 1 |

**Candidates** are the 2,000 cheapest functions found so far that depend on all their inputs and are not yet kept. This matches Experiment 07 v2. Random uses seeds 9100 to 9119.

**Merging across rounds.** Before it is kept, a function is represented by the version that takes least work. After that its version is fixed. If a search finds it again, the copy is merged into it.

**Effort** counts expressions built and definitions generated, as in Experiment 08.

## Two questions, two answers

Use the 15 landmarks and matching rules of Experiment 08. Check every generated definition. The list judges results after an arm finishes, and only hand-picked uses it to choose.

| Question | Yes if |
|---|---|
| **Does keeping help?** | At least 15 of the 20 random arms reach more landmarks than no keeping |
| **Does choosing matter?** | Hand-picked reaches more landmarks than at least 19 of the 20 random arms |

Ties count against a yes in both. If keeping made no difference, 15 or more of 20 would be unlikely, about 2 in 100.

| Keeping helps | Choosing matters | Reading |
|---|---|---|
| Yes | No | Blocks help and almost any will do. No clever rule is needed. |
| Yes | Yes | Random blocks climb, but good ones climb further. A rule has something to gain. |
| No | Yes | Choosing is still the bottleneck, as in Experiment 07. |
| No | No | Keeping blocks is not worth it at this budget. Search deeper instead. |

**Known in advance.** The unfixed search of Experiment 08 had 2 landmarks at 1,200,000 units: floor of half and less-than. No keeping should score about 2.

**My prediction** is the third row. Random blocks add options to every later step, and most functions are still dull.

## Reported but not decisive

- The stall round of each arm, using Experiment 07's rule.
- Highest completed cost by round, and definitions that ran out of fuel.
- **Six fresh functions**, never used to judge an earlier experiment: least common multiple, number of divisors, perfect-square test, power-of-two test, floor of a third, and one Collatz step. They use the same matching ranges as the landmarks. They check whether progress shows up outside the usual list.

## Calibration

**Measured** with hand-picked, no keeping and the two spare seeds. These are not results.

| Arm | Landmarks | Basic | Fresh | Stalls at round |
|---|---:|---:|---:|---:|
| Hand-picked | 9 | 13 | 0 | Still climbing |
| Random 9000 | 1 | 10 | 0 | 2 |
| Random 9001 | 1 | 10 | 0 | 2 |
| No keeping | 2 | — | 0 | — |

- **The gate passes.** Hand-picked needed at least 3 and more than no keeping. It reached floor of half in round 1, four comparisons in round 2, equality, remainder and the pairing function in round 4, and divisibility in round 6.
- **The budget stays at 200,000.** No other round size was tried.
- **No kept function had a wrong merge** among the copies rechecked.
- One arm takes 7 to 31 seconds, so the full run should take about five minutes. A single round needs little memory.

**What this gives away.** Hand-picked and no keeping have no randomness, so their final counts are now known. A random arm must reach at least 3 landmarks to count for keeping, and at least 9 to match hand-picked. Only the 20 random arms are still unseen.

## Order of work

1. Build the fix in a separate executable. Without it, the search must match Experiment 08 exactly.
2. Run part 1. Do not check landmarks.
3. Build the loop. Calibrate with hand-picked and random seeds 9000 and 9001. Check time, memory and the round budget.
4. If hand-picked reaches fewer than 3 landmarks, or does not beat no keeping, stop and revise. The comparison would mean nothing.
5. Commit the protocol, code and settings.
6. Run all arms once. Pass an identical repeat and the independent evaluator before reading outcomes.
7. Publish the result whichever way it falls.

## Commands

```sh
cargo run --locked --release --offline --bin experiment09 -- safety 20000000
cargo run --locked --release --offline --bin experiment09 -- calibrate 200000
cargo run --locked --release --offline --bin experiment09 -- run run-09
python3 -I scripts/verify09.py run-09
```

The first repeats the safety check and needs about 8 GB of memory. The third needs a new directory.

## Known weak points

- **The landmark list is used for a fourth time.** The hand-picked choices were made with it in mind, so that arm is a ceiling and not a discovery. The six fresh functions are a partial check.
- **One budget is tested.** Keeping may help more or less with other round sizes.
- **Six rounds may be too few** to tell a slow climb from a stall.
- **Wrong merges can build up.** A wrongly merged function that is kept affects every later round. Recheck each kept function against the copies merged into it on 0–20, and report any that differ.
- **The second language is still unused.** It stays reserved for a rule that works here.

## What it could lead to

If choosing matters, the next step is an automatic rule on this search, where candidates are no longer mostly repeats. If keeping helps without choosing, the next step is a longer run to see how far random blocks climb.
