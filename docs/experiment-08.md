# Experiment 08 — Search without repeats

**Protocol draft for review. Nothing is implemented, frozen or run** · [Roadmap](ROADMAP.md) · [Experiment 07 study](experiment-07-study.md) · [Experiment 07 v2 results](experiment-07-v2-results.md)

If Axio builds on only one version of each thing it has found, does the same effort get past basic arithmetic?

Every number below is a design choice or a prediction unless labelled as measured.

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

- **Functions:** all inputs 0–5, as before.
- **Expressions:** every variable from 0 to 5, plus 40 fixed points with values up to 100. A recursion step can receive a large earlier result, so small values alone are not enough.

An expression or function that runs out of fuel on a test input is never merged with another. It is counted, and nothing may be built on it.

## Arms

| Arm | Merges |
|---|---|
| Plain | Nothing |
| Functions only | Functions |
| **Full**, the main arm | Functions and expressions |

There is no randomness, so each arm runs once. No arm keeps cheap building blocks, and all use the Experiment 01 costs.

**Equal effort.** Merging takes work too. Every arm is charged one unit for each expression built and one for each definition generated, including those thrown away as repeats. All arms get 20,000,000 units. Report time, memory and evaluation failures beside the results.

## Stage 1: is merging safe?

Compare the full and functions-only arms with the plain search through cost 10. That archive has 52,755 definitions and has already been studied, so nothing new is revealed.

Merging is **safe enough** if the full arm reaches at least 99% of the plain search's functions at the same lowest cost. Functions are compared on 0–5. List every function that is missed.

If it falls short, add more test points and repeat. Do this before the freeze, and do not look at landmarks while doing it.

## Stage 2: does it get further?

Run all arms to 20,000,000 units. Use the 28 reference functions and the matching rules of [Experiment 07](experiment-07.md#did-it-get-anywhere). The list judges the result and never guides the search.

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

## Known weak points

- **Stage 1 only checks shallow functions.** Wrong merges could become more common at higher cost. Sample 1,000 merges from the deepest layer of stage 2, check each on 0–12, and report how many were wrong.
- **Functions are still found in order of size.** Merging removes repeats, not dull functions. Those may grow quickly too.
- **The landmark list has been used before.** This experiment tunes nothing on it, but it is the third use of the same 15 functions.
- **Agreement on test inputs is not proof.** This applies to merges and to landmarks.

## What it could lead to

If merging works, every earlier loop can be rerun with a deeper search. The strongest follow-up would be Experiment 07's comparison of hand-picked, random and rule-chosen blocks. The second language reserved in [version 2](experiment-07-v2.md) stays unused here.
