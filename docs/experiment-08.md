# Experiment 08 — Search without repeats

**Frozen protocol. Stage 1 passes. Stage 2 had not run and no landmark had been checked when this was committed** · [Results](experiment-08-results.md) · [Roadmap](ROADMAP.md) · [Experiment 07 study](experiment-07-study.md) · [Experiment 07 v2 results](experiment-07-v2-results.md)

If Axio builds on only one version of each thing it has found, does the same effort get past basic arithmetic?

Every number below is a design choice or a prediction unless labelled as measured. Any change after the freeze needs a new version.

## Why this question

Most of the search is spent on repeats. **Measured** in the plain search:

| Search | Definitions | Distinct functions | Landmarks of 15 |
|---|---:|---:|---:|
| Round 1 of Experiment 07 | 60,000 | 1,096 that use all their inputs | — |
| Equal-effort search of Experiment 07 v2 | 20,456,476 | not counted | 1 |

Repeats also multiply. Every copy of addition can be called by later definitions, and each of those has copies of its own. Experiment 07 tried to go deeper by choosing good building blocks, and no automatic rule could. This experiment changes no choices. It removes the waste.

## The idea

Two expressions that always give the same value are interchangeable. Keep the first one found, which is also the cheapest, and never build on the others.

- **Merge functions.** `x+y` has many definitions. Only the first may be called later.
- **Merge expressions.** Inside a definition, `x+0` and `x` are the same. Only `x` is used to build larger expressions. Repeats start here, so this should matter more.

This is a known technique in program search, often called observational equivalence. The open question is how far it takes Axio.

## What could go wrong

Axio cannot check that two things are always equal. It compares values on a finite set of test inputs. Two different functions can agree there and be merged by mistake, and then the second is lost along with everything built on it.

There is a direct way to measure the loss. If every merge were correct, the search would still reach **every function the plain search reaches, at the same lowest cost**. A repeat can always be replaced by its cheaper twin. So any function that the plain search finds and the merged search misses, or finds only at higher cost, is evidence of a wrong merge.

## Test inputs

- **Functions:** all inputs 0–12. Every input through 5 must finish within 100,000 fuel.
- **Expressions:** every variable from 0 to 5, plus 40 fixed points with values up to 20. A recursion step can receive a large earlier result, so small values alone are not enough.

**Running out of fuel.** A merged search discards a function that fails on any input through 5, and an expression that fails on every test point. Otherwise a failure counts as a value of its own, so two things merge only if they fail on the same inputs and agree on the rest. Expressions that fail on more than half the points are kept and never merged.

[Stage 1](#stage-1-results) explains why these differ from the first draft.

## Arms

| Arm | Merges |
|---|---|
| Plain | Nothing |
| Functions only | Functions |
| **Full**, the main arm | Functions and expressions |

There is no randomness, so each arm runs once. No arm keeps cheap building blocks, and all use the Experiment 01 costs.

**Equal effort.** Merging takes work too. Every arm is charged one unit for each expression built and one for each definition generated, including those thrown away as repeats. All arms get 20,000,000 units. Report time, memory and evaluation failures beside the results.

## Stage 1: is merging safe?

Compare the full and functions-only arms with the plain search through cost 13. Only counts and missing functions are reported.

Merging is **safe enough** if the full arm reaches at least 99% of the plain search's functions at the same lowest cost. Functions are compared on 0–12. A function is not counted as missed if the merged search has one, at no higher cost, that agrees wherever both finish. List every function that is missed.

If it falls short, add more test points and repeat. Do this before the freeze, and do not look at landmarks while doing it.

### Stage 1 results

**Measured.** Merging is safe enough. Nothing is lost through cost 13.

| Through cost 13 | Effort | Distinct functions | Differ by fuel only | Lost |
|---|---:|---:|---:|---:|
| Plain | 4,594,947 | 9,014 | — | — |
| Functions only | 1,969,196 | 9,001 | 14 | 0 |
| Full | 88,805 | 8,960 | 55 | 0 |

The full arm needs about 52 times less effort to cover the same ground.

**The first draft's check was too weak.** It merged and compared functions on 0–5 only, and reported no loss. Rechecking 1,000 sampled merges on 0–20, at 1,000,000 units, found 31 that were wrong. Merging on 0–12 brought that to 0. The comparison was widened to match.

**The extra expression points matter.** Without them one function is lost at cost 13. Values up to 100 made the search about nine times slower and changed nothing in the comparison, so the limit is 20.

**At full size**, 20,000,000 units, without checking landmarks:

| Arm | Highest completed cost | Distinct functions | Time | Memory |
|---|---:|---:|---:|---:|
| Plain | 14 | 18,557 | 25 s | 2.6 GB |
| Functions only | 14 | 34,867 | 24 s | 1.2 GB |
| Full | 19 | 688,110 | 80 s | 3.9 GB |

- Of 1,000 merges sampled from the deepest layer of the full arm, 3 were wrong on 0–20 and 83 were not settled because fuel ran out. Errors do become more common with depth.
- The full arm discarded 30,054 definitions that failed on 0–5. The plain arm may still build on such functions.
- The full arm's second 10,000,000 units add no functions. They go to building expressions for cost 20, which it does not finish.

## Stage 2: does it get further?

Run all arms to 20,000,000 units. Use the 28 reference functions and the matching rules of [Experiment 07](experiment-07.md#did-it-get-anywhere). The list judges the result and never guides the search.

Test **every generated definition** against the list, including those discarded as repeats. The version kept may match only up to 12 while a discarded one is right beyond it. A match must agree on 0–30 for landmarks with one input, 0–12 for landmarks with two and 0–8 for basic functions, with 250,000,000 fuel for each input. The first match is recorded with the effort spent when it appeared. The check only records, and a test confirms that it does not change the search.

The main arm **gets further** if both hold.

1. It reaches at least 3 landmarks.
2. It reaches at least 2 more landmarks than the plain arm.

| Pattern | Reading |
|---|---|
| Both hold | Much of the stall was waste. Return to choosing building blocks with this search. |
| Deeper, but fewer than 3 landmarks | Depth alone is not enough. Choosing matters after all. |
| Barely deeper | Distinct functions also grow too fast. Merging does not solve the explosion. |

## Is it still climbing?

Report landmarks, highest completed cost and distinct functions at 20,000, 200,000, 2,000,000 and 20,000,000 units. If landmarks keep arriving with each tenfold step, more effort should help. If they stop, the search has stalled in its own way. This is descriptive and does not enter the decision.

## Order of work

1. Implement the search as a separate executable. Leave `src/` and earlier experiments unchanged. With merging off it must match the plain search exactly.
2. Test merging on small cases, including two functions that agree on 0–5 and differ later.
3. Run stage 1. Settle the test points, and check time and memory at full size without reading landmarks.
4. Commit the protocol, code and settings.
5. Run stage 2 once. Pass an identical repeat and the independent evaluator before reading outcomes.
6. Publish the result whichever way it falls.

## Commands

```sh
cargo run --locked --release --offline --bin experiment08 -- safety 13 12 40 20
cargo run --locked --release --offline --bin experiment08 -- run run-08
python3 -I scripts/verify08.py run-08
```

The first repeats stage 1. The second needs a new directory and about 4 GB of memory.

## Known weak points

- **Stage 1 only checks shallow functions.** Wrong merges are more common at higher cost, as the sample above shows. A useful function could be lost that way without a trace.
- **Functions are still found in order of size.** Merging removes repeats, not dull functions. Those may grow quickly too.
- **The landmark list has been used before.** This experiment tunes nothing on it, but it is the third use of the same 15 functions.
- **Agreement on test inputs is not proof.** This applies to merges and to landmarks.

## What it could lead to

If merging works, every earlier loop can be rerun with a deeper search. The strongest follow-up would be Experiment 07's comparison of hand-picked, random and rule-chosen blocks. The second language reserved in [version 2](experiment-07-v2.md) stays unused here.
