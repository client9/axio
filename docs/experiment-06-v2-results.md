# Experiment 06 v2 results — Do learned shapes transfer?

[Protocol](experiment-06-v2.md) · [Version 1 results](experiment-06-results.md) · [Roadmap](ROADMAP.md)

**Suite A is inconclusive. The shared stage ran out of budget, so no arm ran and the question remains open.** No learned, random, frequent or key arm has searched for proofs on suite A. Suite B remains sealed.

The protocol, code and settings were committed in `d4214bb` before the run.

## What ran

All eight stop checks passed. The worst overlaps with a learned order were 611 of 2,000 and 2,397 of 5,000 for random orders, 700 and 3,200 for frequent orders, and 72 and 772 for the key baseline.

The shared stage had to prove its way through 5,181 candidates of sizes 4 through 9. It spent its 1,000,000 expansions after 4,639 of them, with 542 of size 9 left. It checked 3,916 equations. The protocol reports a suite as inconclusive in that case.

## Why the budget ran out

These comparisons were made after the verdict. They are exploratory.

| Shared stage | Old operations | Suite A |
|---|---:|---:|
| Candidates of size 8, expansions each | 20 | 125 |
| Candidates of size 9, expansions each | 45 | 661 |
| Size 9 candidates that exhausted the search | 93 of 7,100 (1.3%) | 186 of 874 (21%) |

Failed searches took 98% of the suite A budget. The limit was carried over from version 1. Calibration used 466,424 expansions on the old operations, which left a margin of about two. The new operations needed more than that.

The measured stage would probably have failed as well. If size 10 cost even as much per candidate as size 9, a budget of 500,000 would cover about 750 candidates. The protocol requires a median of 2,000.

The unproved equations passed screening on every triple through 3. They may be true and beyond this prover, or false at larger inputs. This run does not separate the two.

## Checks

The second evaluator tested all 3,916 checked equations at every planned point without a failure. A separate process replayed the run, and a second run matched byte for byte.

```sh
cargo run --locked --release --offline --bin experiment06v2 -- suite-a run-05 run-06v2a
cargo run --locked --release --offline --bin experiment06v2 -- --replay suite-a run-05 run-06v2a
python3 -I scripts/verify06.py run-06v2a run-06v2a-check.tsv
```

## Next decision

The [version 3 draft](experiment-06-v3.md) adopts both changes below.

Budgets fixed on the old operations do not carry over to operations that are harder for the prover. A third version can keep the question, arms, orders and conditions, and change only how budgets are set.

1. Let the shared stage finish, with a high safety limit. Every arm receives the same store, so its cost favours none of them.
2. Set the measured budget separately for each suite. Run only the forty random arms, and double the budget until their median takes 3,000 candidates. Read only candidates taken. Then run every arm at that budget.

The learned arms have no influence on either rule. No comparison between arms has been seen, so this change does not respond to an outcome. It does respond to suite A costs. Suite B would remain the only sealed test.
