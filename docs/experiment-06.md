# Experiment 06 — Guiding search with learned structure

**Protocol v1, frozen 2026-12-24 before opening either suite** · [Suite A results](experiment-06-results.md) · [Version 2 draft](experiment-06-v2.md) · [Roadmap](ROADMAP.md) · [Input from 05](experiment-05-results.md)

Does using learned templates to order equations of the same size produce more independently checked mathematics for the same computational budget?

Version 1 replaces the original proposal. It fixes the suites, controls, budget and decision rule. Every number below is a design choice or a prediction unless labelled as measured.

## Why the proposal changed

Measurements on the recorded Experiment 02–05 runs exposed the first four problems. Calibration exposed the fifth.

| Measured | Consequence for v1 |
|---|---|
| 666 of 830 eligible templates contain a fixed call to an old operation. | They cannot match equations over fresh operations. Use the other 164. |
| Variable shuffling can change only 37 of those 164 templates. | The Experiment 05 control nearly repeats the treatment. Replace it. |
| 719 of 830 templates have total size 10. | Learned priority also changes the order of sizes and shapes. Control for that schedule. |
| The main reuse arm of 04 tried all 1,250 goals with 556,180 of 1,000,000 expansions. | A budget that lets every arm finish cannot measure ordering. Use a much larger pool. |
| In calibration the size baseline spent 80 expansions per candidate of size 10. The uniform arm averaged 518 over all its candidates. | Ranking by support before size would give up the small lemmas. Rank by support within each size. |

## Freeze before opening a suite

Work in this order. Commit the protocol, code, settings and input checksums before step 3.

1. Implement and test everything on the eight old operations.
2. Calibrate the budget on the old operations using only the size baseline and one uniform control.
3. Generate suite A, apply the stop checks, then run every arm.
4. Open suite B only if suite A passes the [independent check](#evidence-and-implementation) and meets the decision rule.

"Opening" a suite means printing or inspecting its operations, terms, pool or results. Before this draft only aggregate counts of eligible operations and families were computed. Any change made after opening A makes A exploratory and requires a new protocol version. Suite B stays sealed until then.

## Select the suites

Rebuild the full-price archive through cost 10 and arity two with [the enumerator](../src/enumerate.rs). Observe it on 0–5 with 10,000 fuel. Apply these label-free rules in order.

1. Take the first member of each binary group whose output depends on both inputs on the grid.
2. Mark every definition that belongs to an old family by the [Experiment 05 rule](experiment-05.md#freeze-and-split). It has the same successor-erased syntax as one of the eight old operations, or agrees with one on 0–3 under either argument order. Drop every operation whose transitive definitions include a marked one.
3. Keep operations with more than 10 distinct outputs on 0–5.
4. Group the rest into families by the same syntax and grid tests. Also join two operations when one appears in the other's transitive definitions. Take the transitive closure.
5. Represent each family by its lowest ID. Order families by that ID and take the first 16. Odd positions form suite A and even positions form suite B, eight operations each.

Measured counts for step 4 are 42 operations in 19 families. Above 11 outputs only 13 families remain, so 10 is the highest threshold that fills both suites. These counts came from a throwaway script outside the repository. The Rust implementation must reproduce both totals, printing nothing else about the operations, before the settings are frozen. The suites share a grammar and may share small helper definitions. Record those overlaps and do not call the suites statistically independent.

Old and new archives number functions differently. Compare old operations by definition and outputs, never by ID.

## Build one pool per suite

- Enumerate terms through five nodes over zero, successor, three variables and the suite's eight operations, as in [Experiment 03](experiment-03.md#term-language-and-enumeration). This gives 9,492 terms.
- Pair terms that complete and agree on all triples through 2, with 100,000 fuel per term and input. Stop without a completion marker above one million pairs.
- Normalize with the Experiment 05 key and remove duplicates.
- Remove reflexive equations and any equation where one defining unfold at the root of one side gives the other side.

The pool contains no old operation, so training results cannot enter it. All arms receive the same frozen pool. For scale, the old main vocabulary gave 139,634 distinct candidates by the Experiment 03 key.

## Learned templates

Use `run-05/extended/all/`, verified by a new checksum manifest and by replay. Keep eligible templates with no fixed calls. No further learning takes place.

A template matches an equation when some assignment of operations to placeholders and some one-to-one renaming of variables yields it in either orientation. Different placeholders may receive the same operation.

A template's **support** is the number of distinct unordered family pairs bound at any placeholder across its cross-family alignments. Repeated alignments between the same families add nothing. Measured support ranges from 1 to 10. An equation takes the highest support among its matching templates, or zero.

## Arms

Each arm is a permutation of the whole pool.

| Arm | Ordering | Runs |
|---|---|---:|
| Size baseline | Increasing total size, then key | 1 |
| Uniform control | Random permutation | 10 |
| Learned guidance | Increasing size, then decreasing support, then key | 1 |
| Schedule control, ordered | Learned schedule, filled in key order | 1 |
| Schedule control, random | Learned schedule, filled at random | 10 |
| Support first, secondary | Decreasing support, then size, then key | 1 |

The size baseline, learned guidance and the schedule controls finish each size before starting the next. They take the same set of candidates from every completed size, so they differ in the order within a size and in the choice at the size where the budget runs out. Support first was the learned arm in the earlier draft. It is descriptive, has no matched control and never enters the decision.

The **schedule** is the sequence of strata visited by learned guidance. A stratum is the total size plus the tree shape of the normalized equation, with operation IDs and variable names erased. A schedule control visits the same strata in the same sequence, but fills each position with any unused equation from that stratum. It therefore matches learned guidance in size and shape at every position. Only the choice within a stratum differs.

Use seeds 0 through 9 with SplitMix64 and Fisher–Yates. The seed is the initial state. Swap from the last position down, drawing by rejection sampling as in [Experiment 03](../experiments/experiment03/search.rs). A random schedule control shuffles each stratum from one stream, visiting strata by size and then shape.

## Search and budget

Every arm starts with an empty theorem store and makes one pass with no retries. For each candidate, screen all triples through 3 with 100,000 fuel per side and input. Pass survivors to the unchanged Experiment 04 reuse search and checker. An arm may cite only its own earlier theorems.

| Resource | Limit per arm |
|---|---:|
| Proof expansions, the primary budget | 1,000,000 |
| Expansions per goal | 10,000 |
| Candidates taken from the pool | 50,000 |

An arm stops at the first limit it reaches. Measure progress at 10%, 25%, 50% and 100% of the primary budget. Report screening evaluations, checker nodes, template matches and final store size. Report elapsed time outside the deterministic files. Expansions omit the cost of matching against a growing lemma store, so elapsed time matters when interpreting a gain.

**Calibration.** Run the size baseline on the old main pool. Also run the uniform control with seed 0, because an ordering with many cheap refutations could reach the candidate limit when the baseline does not. If either arm takes more than half the pool or stops for any reason other than the primary budget, halve the primary budget and repeat. Stop and revise the protocol if the budget covers fewer than 500 candidates in either arm. From the uniform arm read only candidates taken, expansions, stop reason and elapsed time. Stop and revise as well if the baseline takes fewer than 1,000 candidates of the largest size. Do not run learned guidance, support first or a schedule control on the old pool. Freeze the result for both suites.

Report a suite as inconclusive if any arm exhausts the pool or reaches the candidate limit before spending the primary budget. Also report it as inconclusive if the size baseline, learned guidance or a schedule control takes fewer than 1,000 candidates of the largest size, because those arms would then hardly differ. Support first is exempt from both rules. Report its stop reason.

## Stop checks

After building a pool and before any proof search, require all four conditions.

- The pool holds at least 1,000 candidates of its largest size, so the overlap checks are defined.
- Learned templates match between 5% and 75% of the pool.
- Within the largest size, the first 1,000 candidates of learned guidance and of the size baseline share at most 750. Smaller sizes are left out because both arms complete them.
- The same limit holds between learned guidance and each schedule control.

If a check fails, report the suite as uninformative and run no arms. That is a result about template coverage or pool size. Do not tune the thresholds afterwards.

## Outcomes and decision

The **primary outcome** is the number of checked equations that are not a substitution instance, in either orientation, of another equation checked by the same arm. Compute it over the final store so that proof order does not matter. If two equations are instances of each other, count one.

Learned guidance **helps on a suite** when all of these hold at 100% of budget.

1. Its primary outcome exceeds the size baseline.
2. It exceeds the ordered schedule control and all ten random schedule controls.
3. Its non-instance theorems mention at least as many operations as those of the size baseline.

Beating the size baseline but not the schedule controls means that the preferred shapes explain the gain. A positive result supports template ranking within a size. It says nothing about replacing size order. The claim that learned guidance helps requires both suites. A gain on A alone is unreplicated.

Also report total checked equations, expansions to first proof, proof sizes, refuted and unresolved fractions, results outside the templates and paired differences from every control. Show the range across seeds. For the largest size report candidates taken, equations checked and primary equations separately. In a second accounting, add the training proof search to the learned arm. That cost is measured at 599,250 expansions, from 556,180 in the 04 main reuse arm and 43,070 in 04b. Show it charged in full and divided over the suites run.

## Evidence and implementation

- Add `experiment06` as a separate executable. Leave Experiments 01–05 unchanged. The Experiment 04 importer accepts only its two published archives, so this experiment needs its own versioned suite format.
- Keep one ordered event log per arm with candidate ID, position, support, matching template, stratum, charges, disposition and theorem ID. Save certificates and dependencies in the existing formats.
- Verify that every arm is a permutation of the same pool, that each schedule control visits the learned strata in sequence, that these arms and the baseline never return to a smaller size, and that removing support recovers the baseline order.
- Test every checked equation with a second evaluator that shares no code with the Rust evaluator, prover or checker. It must compute directly from the stored recurrences in the suite's definitions, without closed forms, and use arbitrary-precision integers. Test all triples through 4 plus a fixed, seeded set of larger inputs, under explicit resource limits. Report the points completed and skipped for each equation. Keep the script in `scripts/` as a verification tool. It is not part of the Rust system and never feeds results back into a search. Run it on the old operations before the freeze.
- Treat any checked equation that fails this test as a reason to stop. Withhold that suite's results, keep suite B sealed and find the defect. If the prover, checker or evaluator is at fault, recheck the Experiment 04 and 05 archives too. Passing the test does not prove that the checker is sound.
- Replay every proof in a separate process. Reproduce each suite twice and compare byte for byte. Extend `scripts/reproduce.sh` once results are published.
- Test family exclusion, one-to-one variable matching, instance counting, both budget stops and each stop check on synthetic input.
- Seal the primary results before applying human labels.

## Calibration on the old operations

Measured on `run-05/vocabulary.tsv`. These are not suite results.

| Arm | Candidates | Expansions | Stop | Elapsed |
|---|---:|---:|---|---:|
| Size baseline | 21,602 | 1,000,000 | Primary budget | 18.7 s |
| Uniform, seed 0 | 1,929 | 1,000,000 | Primary budget | 2.3 s |

Both arms stay below half of the 139,226 candidates, so the primary budget remains 1,000,000. The pool has 139,634 distinct equations before the unfold filter, the same count as Experiment 03. The filter removes 408. The Rust selection reproduces 42 operations in 19 families.

The size baseline checked 21,119 equations, 4,038 of them primary. The independent evaluator completed all 125 grid points and 24 larger points for each equation without a failure. It also passed all 1,520 theorems from the extended Experiment 05 store, skipping 38 of 36,480 larger evaluations at its step limit. It rejected a planted false equation.

The baseline took all 14,911 candidates of sizes 4 through 9 for 466,424 expansions. It spent the other 533,576 on 6,691 of the 124,315 candidates of size 10. On this pool just over half of the budget would therefore measure the choice within the largest size, and the 1,000-candidate requirement is met. The suites may divide their budgets differently.

**Revision after calibration.** The earlier draft ranked by support before size. The uniform arm took 1,929 candidates in total, fewer than half of the baseline's 4,038 primary theorems, and 135 of the 164 usable templates have size 10. A learned arm with a similar cost per candidate would have lost for giving up small lemmas, whatever its templates contributed. Version 1 now ranks by support within each size. The change used only old-operation counts and preceded the freeze. Learned guidance has not been run on the old pool.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment06 -- count run-05
cargo run --locked --release --offline --bin experiment06 -- calibrate run-05 run-06-cal
cargo run --locked --release --offline --bin experiment06 -- --replay calibrate run-05 run-06-cal
python3 -I scripts/verify06.py run-06-cal run-06-cal-check.tsv
```

`count` prints only the two totals. `suite-a` runs only when [the settings](../experiments/experiment06/plan.tsv) say `frozen true`. `suite-b` also requires a completed suite A that meets the decision rule and a passing evaluator report with matching checksums. Input checksums are in [frozen-05.tsv](../experiments/experiment06/frozen-05.tsv). Replay the Experiment 05 archive separately with its own executable.

Three details follow from the implementation. Strata use the orientation of the normalized equation. When several matching templates share the highest support, the log names the first in the archive order. The last goal of an arm may receive less than 10,000 expansions, and the log marks a failure there as `truncated`.

If guidance helps on both suites, vary the primitives and cost model next. Otherwise use the event logs to separate template coverage, ranking errors and proof-search limits before changing the policy. Generating candidates directly from templates is a later experiment.
