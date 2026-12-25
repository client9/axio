# Experiment 08 results — Search without repeats

[Protocol](experiment-08.md) · [Experiment 07 v2 results](experiment-07-v2-results.md) · [Roadmap](ROADMAP.md)

**It gets further.** Building on one version of each function and expression reached 7 of 15 landmarks. The plain search reached 1 with the same effort. No building blocks were chosen, by a rule or by hand.

The protocol, code and settings were committed in `402cf45` before stage 2 ran.

## Result

| Condition | Needed | Found | Met |
|---|---|---|---|
| Enough landmarks | At least 3 | 7 | **Yes** |
| More than the plain search | At least 2 more | 6 more | **Yes** |

| Arm, 20,000,000 units | Landmarks of 15 | Basic of 13 | Highest completed cost | Distinct functions |
|---|---:|---:|---:|---:|
| Plain | 1 | 10 | 14 | 18,557 |
| Functions only | 1 | 12 | 14 | 34,867 |
| **Full** | **7** | 11 | 19 | 688,110 |

The protocol reads this as: **much of the stall was waste. Return to choosing building blocks with this search.**

## What it reached

| Landmark | Cost | Effort when found |
|---|---:|---:|
| Floor of half | 12 | 37,663 |
| Less-than | 16 | 914,703 |
| Maximum | 17 | 1,952,630 |
| Divisibility | 18 | 4,253,669 |
| Minimum | 18 | 4,254,797 |
| Absolute difference | 18 | 4,309,815 |
| Remainder | 19 | 9,354,293 |

It builds in layers without being told to. Maximum is `x + (y − x)`, where the subtraction stops at zero. It uses addition and truncated subtraction, which uses predecessor.

Not reached: equality, quotient, greatest common divisor, primality, integer square root, Fibonacci numbers, binomial coefficients and the pairing function.

## Is it still climbing?

| Effort | Plain | Functions only | Full |
|---:|---:|---:|---:|
| 20,000 | 0 | 0 | 0 |
| 200,000 | 0 | 0 | 1 |
| 2,000,000 | 1 | 1 | 3 |
| 20,000,000 | 1 | 1 | 7 |

Yes, through this budget. The explosion is slowed, not removed. From cost 16 to cost 19 the full search went from 113,450 distinct functions, with part of cost 17 included, to 688,110. Each further cost will take several times more effort. The last 10,000,000 units added nothing, because they went to preparing cost 20.

## What merging lost

**The full arm missed exponentiation, which functions-only found at cost 15.** This part was examined after the outcome and is exploratory.

The merge was correct and still did harm. `x·y` and `y·x` always agree, so only the first was kept. They do not take the same work. Exponentiation built on one needs about 24,000 fuel at 5⁵. Built on the other it needs about 3,100,000. The limit is 100,000, so the version that remained was discarded.

Stage 1 could not show this. Its plain search stopped at cost 13, two short of exponentiation. "Nothing lost" holds through cost 13 only. The full arm discarded 30,054 definitions that ran out of fuel, and some may be useful functions in slow forms.

The loss counts against the full arm, so it does not weaken the main result. A later version should let the cheaper-to-run copy replace the first, or evaluate more efficiently.

## Limits

- This was the third use of the same 15 landmarks. Nothing here was tuned on them.
- Five of the seven are comparisons. Only two of the nine number theory functions were reached.
- Hand-picked blocks in Experiment 07 v2 also reached 7, sharing six with this list, in six rounds of 60,000 definitions. Effort is counted differently there, but choosing well still looks far cheaper.
- Matches agree on a finite range and are not proofs.
- One language and one budget were tested.

## Checks

All finished before any outcome was read. A second full run matched byte for byte. The separate Python evaluator confirmed all 42 reported matches across the three arms. It checks basic functions on 0–5 and landmarks on their full range. Before the freeze, 153 tests, Clippy and the reproduction script passed. Two runs side by side took about four minutes.

## Next decision

Combine the two findings. Experiment 07 showed that well-chosen blocks go far on little effort, and that no rule could choose them from candidates that were mostly repeats. This search supplies far better candidates for the same effort.

The natural next test is Experiment 07's loop on this search, with hand-picked, random and no-keeping arms first. If random blocks now climb, keeping things may matter more than choosing them. If only hand-picked climbs, choosing is still the bottleneck. Fix the fuel problem first, as a new version with its own safety check. [Experiment 09](experiment-09.md) drafts both steps.
