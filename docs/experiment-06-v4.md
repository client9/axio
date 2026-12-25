# Experiment 06 v4 — Do learned shapes help while they last?

**Protocol v4, frozen before suite B was opened. Checked on the old operations and suite A** · [Suite B results](experiment-06-v4-results.md) · [Version 3](experiment-06-v3.md) · [Version 3 results](experiment-06-v3-results.md) · [Roadmap](ROADMAP.md)

Do learned shapes lead to more checked mathematics than randomly ordered shapes, at a budget small enough that the templates still have shapes to offer?

This is a single test on suite B, the last sealed suite. Rules not mentioned here carry over from version 3.

## Where the hypothesis comes from

In version 3, learned shapes did not meet the decision rule on suite A at 8,000,000 expansions per arm. After the verdict, the milestones showed the learned median ahead of all forty random arms at 25% of that budget and ahead of 23 at the end. Every learned arm had by then taken all 4,636 first-pass candidates of the shapes that the templates rank.

The hypothesis was chosen because suite A shows it. Suite A therefore cannot support it. Version 4 also does not change the version 3 result, which stands at its planned budget.

## What changes

| Rule | Version 3 | Version 4 |
|---|---|---|
| Required median candidates, random arms | 3,000 | 1,000 |
| Suites | A, then B if A succeeds | B only |
| New stop check | None | First pass over matched shapes holds at least 3,000 candidates |
| Window for equal-candidate comparison | 2,000 | 1,000 |

The shared stage, arms, seeds, shape scores, passes, overlap checks, primary outcome, three conditions and inconclusive rules are those of version 3. The budget still starts at 500,000 expansions per arm and doubles up to 16,000,000. Only candidate counts of the random arms decide it.

**Why 1,000.** On suite A this rule accepts 2,000,000 expansions, where the random median was 1,168 candidates. Learned arms took a median of 3,389 of the 4,636 matched candidates by that point.

**Why a supply check.** The question is meaningful only while matched shapes remain. The check uses the pool and the shape scores, without any proof search. Suite A had 4,636 such candidates and the old pool 10,173. If suite B has fewer than 3,000, report it as uninformative.

**If learned arms still run out.** Report how many learned arms finished their first pass over matched shapes and at what cost. This does not void the result. Learned arms that exhaust the templates early had the same budget as the others.

## Decision

Learned shapes help on suite B when the median of the ten learned runs meets all three conditions at the accepted budget.

1. It exceeds at least 39 of the 40 random arms.
2. It exceeds the median of the frequent arms.
3. It exceeds the key baseline.

There is one endpoint. Earlier milestones, equal-candidate counts and results by shape score are descriptive and cannot rescue a failed condition.

| Outcome on suite B | What may be claimed |
|---|---|
| All three hold | Learned shapes helped at this budget on one unseen suite. Replication needs new operations. |
| Only the first holds | Learned shapes beat random ones, but a simpler rule does as well. |
| The first fails | The early lead on suite A did not replicate. |
| Uninformative or inconclusive | No claim in either direction. |

The frequent condition may decide the result. On suite A the frequent arm had nearly the same yield per candidate as the learned arms, and learned arms led it because their candidates were cheaper to prove. Report the cost per candidate beside every comparison.

**Suite B is spent once opened, whatever the outcome.** Do not change the budget, rerun with other settings or add conditions afterwards. Experiment 06 ends with this run. Suites A and B share a grammar and may share helper definitions, so report their overlap and do not call them independent samples.

## Before the freeze

1. Implement version 4 as a separate executable. Leave versions 1 to 3 unchanged.
2. Test the supply check and the new budget threshold on synthetic input.
3. Rehearse on the old operations, without learned or frequent proof search. The first budget should be accepted as before.
4. Run the full program on suite A as a development check. The accepted budget should be 2,000,000. The random arms should match the version 3 round at that budget event for event. Learned, frequent and key arms should match the start of their version 3 runs until the last goal, which may be cut short. This is the first full-scale use of the doubling rule in version 4 and is not evidence for the hypothesis.
5. Confirm that `suite-b` refuses to run before the freeze and creates no files.

### Checks measured before the freeze

- **Old operations.** The first budget of 500,000 was accepted. The shared stage and all 41 arms gave the same events as version 3. No learned or frequent order entered proof search.
- **Suite A, development only.** The rule accepted 2,000,000 expansions with a random median of 1,168 candidates. The shared stage and the random arms in all three rounds matched version 3 event for event. The 21 other arms matched the start of their version 3 runs until the last goal, which the smaller budget cut short in each case.
- **Template supply.** Suite A offers 4,636 first-pass candidates of matched shapes. Learned arms took 3,253 to 3,581 of them, so none ran out.
- **Proofs.** Both runs replayed. The second evaluator tested 43,459 equations from the old operations and 15,864 from suite A without a failure.
- **Seal.** `suite-b` refused to run and created no files.

The program reports `helps` for suite A. That was known in advance from the version 3 milestones, and it is not evidence. Suite A took about seven minutes.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment06v4 -- rehearse run-05 run-06v4-old
cargo run --locked --release --offline --bin experiment06v4 -- develop run-05 run-06v4-dev
cargo run --locked --release --offline --bin experiment06v4 -- suite-b run-05 run-06v4b
```

Put `--replay` before a command to replay its saved run. `suite-b` runs only when [the settings](../experiments/experiment06v4/plan.tsv) say `frozen true`.

## The run

1. Commit the protocol, code and settings.
2. Run suite B once.
3. Pass the independent evaluator, replay and an identical repeat before reading outcomes. If an equation fails the evaluator, withhold the result and find the defect.
4. Publish the result, whichever way it falls.

Costs on suite B are unknown. Suite A took 33 minutes at 8,000,000 expansions. A run there at 2,000,000 should take about a quarter of that.
