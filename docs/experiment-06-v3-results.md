# Experiment 06 v3 results — Do learned shapes transfer?

[Protocol](experiment-06-v3.md) · [Version 2 results](experiment-06-v2-results.md) · [Roadmap](ROADMAP.md)

**On suite A, learned shapes do not meet the decision rule.** At the full budget the median learned run beat 23 of 40 random arms, and the rule requires 39. It did beat the frequent arms and the key baseline. The claim that learned shapes transfer is not supported. Suite B remains sealed.

The protocol, code and settings were committed in `019ccd3` before the run. This is the first Experiment 06 run in which the arms were compared.

## Result

| Condition | Learned median | Control | Met |
|---|---:|---|---|
| Exceeds at least 39 of 40 random arms | 6,002 | Exceeds 23. Random median 4,978, range 3,520 to 9,901. | **No** |
| Exceeds the frequent median | 6,002 | 5,558 | Yes |
| Exceeds the key baseline | 6,002 | 5,744 | Yes |

The outcome counts primary theorems over the shared and measured stages. The ten learned runs ranged from 5,724 to 7,666. All ten frequent runs gave the same totals, so they act as one control rather than ten.

## Budget

The shared stage finished 5,181 candidates for 1,309,931 expansions and checked 4,333. The random arms then set the measured budget.

| Budget per arm | Median candidates, random arms | Accepted |
|---:|---:|---|
| 500,000 | 257 | No |
| 1,000,000 | 570 | No |
| 2,000,000 | 1,168 | No |
| 4,000,000 | 2,111.5 | No |
| 8,000,000 | 5,094 | Yes |

Rejected rounds cost 300,000,000 expansions in total. The templates cost 599,250 to learn. Every arm in the comparison stopped on its budget.

## What the run suggests

Everything in this section was examined after the verdict. It is exploratory and does not change the result.

**Learned arms led early and lost the lead late.**

| Share of budget | Learned median | Random median | Random maximum | Random arms beaten | Frequent | Key |
|---:|---:|---:|---:|---:|---:|---:|
| 10% | 3,876.5 | 2,575 | 3,348 | 40 of 40 | 3,324 | 2,639 |
| 25% | 4,861.5 | 2,939 | 4,563 | 40 of 40 | 3,588 | 3,336 |
| 50% | 5,436 | 3,376.5 | 5,904 | 37 of 40 | 5,029 | 4,116 |
| 100% | 6,002 | 4,978 | 9,901 | 23 of 40 | 5,558 | 5,744 |

**The templates ran out.** Only 59 of the 366 shapes have a positive score. Their first pass holds 4,636 candidates, and every learned arm took all of them. Candidates of matched shapes used 4.4 to 4.5 of the 8 million expansions in each learned run. The rest of the budget went to shapes that the templates do not rank, in random order. The budget rule looked only at random arms, so it could not see this limit.

**The early lead was mostly cost, with some yield.** The first 2,000 candidates compare as follows.

| Arm | Primary theorems, median | Expansions, median |
|---|---:|---:|
| Learned | 3,903.5 | 835,290 |
| Frequent | 3,881 | 2,019,699 |
| Random | 3,380.5 | 3,465,946 |
| Key | 3,618 | 2,751,505 |

The learned median exceeds the best random arm, 3,745, at equal candidates. No random arm spent less than the learned median. The frequent arm had nearly the same yield at more than twice the cost. So most of the learned yield may come from preferring common shapes, while the lower cost does not.

**The random arms spread widely.** Their primary outcome correlates with candidates taken at 0.998. Arms that reached cheap shapes early did very well. Some of the best shapes on suite A are shapes that the templates do not cover.

## Checks

The second evaluator tested all 20,123 checked equations at every planned point without a failure. A separate process replayed all proofs, and a second full run matched byte for byte. All three finished before any outcome was read.

```sh
cargo run --locked --release --offline --bin experiment06v3 -- suite-a run-05 run-06v3a
python3 -I scripts/verify06.py run-06v3a run-06v3a-check.tsv
sh scripts/check-06v3.sh run-05 run-06v3a
```

One full run takes about 33 minutes on ten cores, so `scripts/reproduce.sh` leaves it out. The check script replays a saved run and verifies the counts above.

## Next decision

[Version 4](experiment-06-v4.md) ran the suite B test described below. See [its results](experiment-06-v4-results.md).

The early lead is a hypothesis, not a finding. It came from looking at suite A after the verdict. Suite B can test it once, under a new version frozen beforehand.

A fourth version could ask whether learned shapes help **while the templates still have shapes to offer**. One simple rule keeps the design and lowers the required random median from 3,000 candidates to 1,000. On suite A that rule would have chosen 2,000,000 expansions, the 25% row above. The version would go straight to suite B, because suite A generated the hypothesis. A positive result would rest on one suite, and replication would need a new source of operations.

The alternative is to stop here and report that learned shapes did not help at the planned budget.
