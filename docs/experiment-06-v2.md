# Experiment 06 v2 — Do learned shapes transfer?

**Protocol v2, frozen 2026-12-24 before any proof search on a suite** · [Suite A results](experiment-06-v2-results.md) · [Version 3 draft](experiment-06-v3.md) · [Version 1](experiment-06.md) · [Version 1 results](experiment-06-results.md) · [Roadmap](ROADMAP.md)

Do equation shapes that recurred across old operations lead to more independently checked mathematics on new operations than randomly chosen shapes, for the same budget?

Version 1 asked whether template support could order equations. Its support score turned out to rank shapes and rarely separated equations of one shape. Version 2 tests that shape ranking directly. Rules not mentioned here carry over from version 1. Every number is a design choice unless labelled as measured.

## What changes

| Version 1 | Version 2 |
|---|---|
| Rank each equation by support. | Rank each shape by its highest support. |
| Finish one shape before starting the next. | Take up to 100 candidates per shape in each pass. |
| Each arm repeats the small sizes. | All arms share one proof run through the smaller sizes. |
| Controls keep the learned shapes and vary the choice within them. | Controls keep the choice within shapes and vary the order of shapes. |
| Ten random controls, one learned order | Forty random controls, ten learned orders with random tie breaks |

## What is already known

| Material | Seen before this draft | Role in version 2 |
|---|---|---|
| Old operations | Everything | Implementation, calibration and separation check |
| Suite A | Pool counts, support by shape and order overlaps. No proof search has run. | First test. Its proof results are unseen, but its pool informed this design. |
| Suite B | Nothing beyond the selection rule | Sealed replication |

The selection rule leaves three families outside both suites. A later replication needs another source of operations.

## Two stages

**Shared stage.** Take every candidate below the largest size in version 1 baseline order, increasing size then key. Prove them once with an empty initial store. Allow 1,000,000 expansions and 50,000 candidates. If either limit is reached first, report the suite as inconclusive. Every arm starts from a copy of the resulting theorem store.

**Measured stage.** Arms differ only here, on candidates of the largest size. Each arm receives the same new budget, set by calibration. It adds its own theorems to its own copy of the store. The limits per goal, screening, prover and checker are those of version 1.

## Order the shapes

A **shape** is a version 1 stratum at the largest size. Its **score** is the highest template support among its candidates, or zero when nothing matches. Its **count** is its number of candidates in the pool.

Shuffle the candidates of each shape once with a fixed seed. Every shape-ordered arm uses these same shuffled lists. An arm ranks all shapes, then makes passes through the ranking. Each pass takes the next 100 candidates of each shape, or all that remain. These arms therefore differ only in the ranking.

| Arm | Ranking of shapes | Runs |
|---|---|---:|
| Learned | Decreasing score, ties at random | 10 |
| Random | Random permutation | 40 |
| Frequent | Decreasing count, ties at random | 10 |
| Key baseline | None. Take candidates in key order, as in version 1. | 1 |

The frequent arm tests a simple explanation. Shapes with many candidates in the new pool may be the same shapes that gathered support in training. If ranking by count does as well, the templates add nothing. Record all seeds in the settings.

## Separation measured before the draft

A script outside the repository computed these overlaps from the old pool and the opened suite A pool. It ran no proof search. It kept key order within each shape and used five learned orders and twenty random ones. The implementation must measure them again under the final rules.

| Pool | Window | Random | Frequent | Key baseline |
|---|---:|---:|---:|---:|
| Old | 2,000 | 0–20% | 20–25% | 0% |
| Old | 5,000 | 13–27% | 55–56% | 3% |
| Suite A | 2,000 | 0–32% | 25–35% | 9–15% |
| Suite A | 5,000 | 26–45% | 60–63% | 34–37% |

Suite A has 366 shapes of size 10, and 59 have a positive score. The first pass over those 59 takes 4,636 candidates. Without the limit of 100 per shape, learned orders that differ only in tie breaks shared as little as 0% of their first 2,000 candidates, because a few large shapes filled the window. With the limit they shared 85%.

## Stop checks

Require all of these before any proof search on a suite. Run the same checks on the old pool before the freeze.

- The largest size holds at least 5,000 candidates.
- Between 5% and 75% of its shapes have a positive score.
- Within the first 2,000 candidates and within the first 5,000, every learned order shares at most 75% with every random order, every frequent order and the key baseline.

If a check fails, report the suite as uninformative and do not tune the thresholds.

## Calibration

Use the old pool. Run the shared stage, the key baseline and all forty random arms with 500,000 expansions in the measured stage. If the median random arm takes fewer than 3,000 candidates, double the measured budget and repeat, up to 2,000,000. Stop and revise the protocol if that is not enough. Freeze one budget for both suites.

Report the spread of primary outcomes across the random arms. It shows how large a gain must be to stand out. If all forty agree within 1%, revise the protocol, because the ranking of shapes then hardly matters. Do not run proof search for the learned or frequent orders on the old pool. The templates came from those operations.

### Calibration measured on the old pool

The separation checks passed under the final rules. The worst overlaps with a learned order were 600 of 2,000 and 1,819 of 5,000 for random orders, 500 and 2,800 for frequent orders, and 0 and 15 for the key baseline. Of 718 shapes, 103 have a positive score.

The shared stage took all 14,911 smaller candidates for 466,424 expansions and checked 14,576. The first measured budget of 500,000 was accepted.

| Arm | Candidates taken | Primary outcome |
|---|---:|---:|
| Key baseline | 6,676 | 4,034 |
| Forty random arms, range | 2,268–9,250 | 4,192–6,404 |
| Forty random arms, median | 4,749.5 | 5,003 |

No learned or frequent order entered proof search. The second evaluator tested all 43,459 checked equations without a failure and skipped 135 of 1,043,016 larger evaluations at its step limit. Separate replay passed.

**What calibration showed, and what changed before the freeze.**

- **The primary outcome mostly measures cost.** Across the random arms its correlation with candidates taken is 0.96. Arms win by drawing shapes that are cheap to prove. A gain for learned shapes could mean only that. The comparison after 2,000 candidates was added to show the difference.
- **Only a large effect will show.** The random arms vary widely. Their standard deviation is 543. On this pool a learned median would need to exceed 6,066, or 21% above the random median, to beat 39 of 40.
- **The key baseline is weak here.** Every random arm beat it, so the third condition may add little.
- **One slow arm can void a suite.** The slowest random arm took 2,268 candidates, close to the earlier minimum of 2,000 for each of the 61 arms. The minimum now applies to the median of each group.

## Outcome and decision

The **primary outcome** keeps the version 1 definition. Count checked equations that are not an instance of another equation checked by the same arm, over the shared and measured stages together.

Learned shapes **help on a suite** when all of these hold for the median of the ten learned runs.

1. It exceeds at least 39 of the 40 random arms.
2. It exceeds the median of the ten frequent arms.
3. It exceeds the key baseline.

If the learned ranking were just another random ranking, a single run would meet the first condition with a probability of about 5%, or 2 in 41. Meeting only the first condition shows that learned shapes beat random ones, but not that templates are needed or useful in practice. Report each condition separately.

Report a suite as inconclusive if any arm exhausts its pool or reaches a candidate limit in the measured stage. Also report it as inconclusive if the median arm of any group takes fewer than 2,000 candidates there. The key baseline is a group of one. Slower single arms still count in every comparison.

Report the primary outcome again after the first 2,000 measured candidates of each arm, with the expansions they cost. This separates shapes that yield more from shapes that are cheap to prove. It is descriptive and never enters the verdict. Leave out arms that took fewer candidates.

Also report the version 1 secondary measures, progress at 10%, 25%, 50% and 100% of the measured budget, and results by shape score. Report the number of operations mentioned, without a condition on it. Show the training cost of 599,250 expansions in a separate accounting.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment06v2 -- calibrate run-05 run-06v2-cal
cargo run --locked --release --offline --bin experiment06v2 -- --replay calibrate run-05 run-06v2-cal
python3 -I scripts/verify06.py run-06v2-cal run-06v2-cal-check.tsv
```

Calibration takes about two minutes on ten cores. `suite-a` runs only when [the settings](../experiments/experiment06v2/plan.tsv) say `frozen true`. `suite-b` also needs a positive version 2 run on suite A and a passing evaluator report.

## Order of work

1. Implement version 2 as a separate executable with its own settings. Leave version 1 and its suite A run reproducible.
2. Test on synthetic input that all arms share the first stage, that passes respect the limit, that arms differ only in the ranking and that each condition can fail alone.
3. Run the separation checks and calibration on the old pool.
4. Commit the protocol, code, settings and checksums.
5. Run suite A. Pass the independent evaluator, replay and repeat before reading outcomes.
6. Open suite B only if suite A meets all three conditions and passes those checks.

The claim that learned shapes transfer requires both suites. Because the suite A pool informed this design, a gain on A alone is exploratory. Any change after step 4 needs another version.

If the claim fails, the templates may still be true of new operations without being a good guide to search. Study a score that separates equations within one shape as a new experiment.
