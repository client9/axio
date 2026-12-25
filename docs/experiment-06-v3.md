# Experiment 06 v3 — Do learned shapes transfer, with budgets set per suite?

**Protocol v3, frozen 2026-12-24 before any arm ran on a suite** · [Suite A results](experiment-06-v3-results.md) · [Version 4 draft](experiment-06-v4.md) · [Version 2](experiment-06-v2.md) · [Version 2 results](experiment-06-v2-results.md) · [Roadmap](ROADMAP.md)

Version 3 keeps the question, arms, seeds, shape scores, passes, stop checks, primary outcome and three conditions of version 2. It changes how budgets are set and what makes a suite inconclusive. Rules not mentioned here carry over.

## Why another version

In version 2 the shared stage on suite A spent 1,000,000 expansions before finishing the smaller sizes. A candidate of size 9 cost 661 expansions there, against 45 on the old operations. Budgets fixed on the old operations do not fit operations that are harder for the prover.

## What is already known

| Material | Seen before this draft | Role in version 3 |
|---|---|---|
| Old operations | Everything except proof search in learned or frequent order | Rehearsal |
| Suite A | Pool counts, order overlaps and the costs of an unfinished shared stage. No arm has run. | First test |
| Suite B | Nothing beyond the selection rule | Sealed replication |

Suite A costs prompted this version, and its pool informed version 2. A gain on suite A alone is therefore exploratory.

## Budgets

**Shared stage.** Finish every candidate below the largest size. A safety limit of 20,000,000 expansions replaces the earlier 1,000,000. Every arm starts from the same store, so the cost of this stage favours none of them.

**Measured stage.** Set one budget per suite as follows.

1. Run the forty random arms with 500,000 expansions each.
2. Read only the number of candidates each arm took. If the median is at least 3,000, accept the budget.
3. Otherwise double the budget and run the forty arms again from the shared store, up to 16,000,000.
4. Run the learned, frequent and key arms once at the accepted budget. Compare them with the random arms of that round.

The program makes this decision without printing outcomes. Learned arms cannot influence it, because they start after the budget is fixed. Rejected rounds are kept as evidence and never enter the comparison.

## When a suite is inconclusive

- The shared stage reaches its safety limit.
- No allowed budget gives the random arms a median of 3,000 candidates.
- Any arm in the comparison stops for a reason other than its budget.

Version 2 also required the median arm of every group to take 2,000 candidates. Version 3 drops that rule. The budget rule already gives random arms enough candidates. A learned or key arm that takes few candidates had the same budget and spent it on expensive proofs. That is a result against it, and calling it inconclusive would hide a loss. The descriptive comparison after 2,000 candidates still leaves out arms that took fewer.

## Conditions, unchanged

Learned shapes help on a suite when the median of the ten learned runs meets all three.

1. It exceeds at least 39 of the 40 random arms.
2. It exceeds the median of the ten frequent arms.
3. It exceeds the key baseline.

Version 2 calibration showed that the primary outcome closely follows the number of candidates taken. Read any gain together with the comparison after 2,000 candidates. Without a gain there, learned shapes were cheaper to prove but not more productive per candidate.

Report the cost of the budget rounds with the training cost, outside the comparison.

## Rehearsal on the old operations

Measured on the old operations. These are not suite results.

The shared stage finished, and the first budget of 500,000 was accepted with a median of 4,749.5 candidates in the random arms. The range was 2,268 to 9,250. The shared stage, the key baseline and all forty random arms produced the same events and proof dependencies as the version 2 calibration. No learned or frequent order entered proof search.

The second evaluator tested all 43,459 checked equations without a failure and skipped 135 of 1,043,016 larger evaluations. Separate replay passed.

The old operations never needed a second budget round. Doubling, both safety limits and the order in which arms start are tested only on small synthetic vocabularies. Suite A will probably need several rounds. If a candidate of size 10 costs as much there as one of size 9 did, 3,000 candidates need about 2,000,000 expansions.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment06v3 -- rehearse run-05 run-06v3-old
cargo run --locked --release --offline --bin experiment06v3 -- --replay rehearse run-05 run-06v3-old
python3 -I scripts/verify06.py run-06v3-old run-06v3-old-check.tsv
```

`suite-a` runs only when [the settings](../experiments/experiment06v3/plan.tsv) say `frozen true`. `suite-b` also needs a positive version 3 run on suite A and a passing evaluator report.

## Order of work

1. Implement the budget rule and test it on synthetic input. Rehearse on the old operations without learned or frequent proof search.
2. Commit the protocol, code and settings.
3. Run suite A. Pass the independent evaluator, replay and repeat before reading outcomes.
4. Open suite B only if suite A meets all three conditions and passes those checks.

The claim that learned shapes transfer requires both suites. Any change after step 2 needs another version. Suite B is the last unopened suite, so changing the design after opening it would need a new source of operations.
