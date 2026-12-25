# Experiment 06 v4 results — Do learned shapes help while they last?

[Protocol](experiment-06-v4.md) · [Version 3 results](experiment-06-v3-results.md) · [Roadmap](ROADMAP.md)

**On suite B, learned shapes meet the decision rule.** The median learned run beat all 40 random arms, the frequent arms and the key baseline. The lead over random shapes is large. The lead over frequent shapes is 21 theorems in 3,575, too small to show that learning beats simply preferring common shapes.

The protocol, code and settings were committed in `0f8aedb` before suite B was opened. This was the only planned test, and Experiment 06 ends here.

## Result

| Condition | Learned median | Control | Met |
|---|---:|---|---|
| Exceeds at least 39 of 40 random arms | 3,575 | Exceeds 40. Random median 2,147.5, range 1,732 to 2,687. | Yes |
| Exceeds the frequent median | 3,575 | 3,554 | Yes |
| Exceeds the key baseline | 3,575 | 2,314 | Yes |

The outcome counts primary theorems over the shared and measured stages. The learned runs ranged from 3,542 to 3,635, so even the weakest beat the best random arm. All ten frequent runs were identical and act as one control. Nine of the ten learned runs exceeded it.

**The claim allowed by the protocol:** learned shapes helped at this budget on one unseen suite. Replication needs new operations.

## Budget and cost

The shared stage finished 5,477 candidates for 679,234 expansions and checked 4,881. The random arms set the measured budget at 2,000,000 expansions, where their median was 1,445 candidates. The two rejected rounds, at 500,000 and 1,000,000, cost 60,000,000 expansions.

| Arm | Candidates, median | Checked, median | Expansions per candidate, median |
|---|---:|---:|---:|
| Learned | 3,929 | 3,397 | 509 |
| Frequent | 4,232 | 3,964 | 473 |
| Random | 1,445 | 1,020.5 | 1,384 |
| Key | 1,963 | 1,568 | 1,019 |

Learned and frequent arms went further mainly because their candidates were cheaper to prove.

**Stop checks.** All passed. Of 471 shapes, 69 match a template. Their first pass holds 5,400 candidates, and learned arms took 3,864 to 4,040, so none ran out. Suites A and B share two helper definitions, `f37` and `f45`, so they are not independent samples.

## How far the result goes

The first two points were examined after the verdict and are descriptive.

**The lead over frequent shapes is fragile.** Learned arms led at every milestone, but the gap closed by the end.

| Share of budget | Learned median | Frequent | Random median | Random maximum | Key |
|---:|---:|---:|---:|---:|---:|
| 10% | 2,499 | 2,275 | 1,632.5 | 2,095 | 1,624 |
| 25% | 2,661.5 | 2,387 | 1,698.5 | 2,103 | 1,852 |
| 50% | 2,978 | 2,609 | 1,819 | 2,263 | 2,195 |
| 100% | 3,575 | 3,554 | 2,147.5 | 2,687 | 2,314 |

At equal candidates the order reverses. After 1,000 candidates the frequent arm had 2,272 primary theorems and the learned median was 2,092.

**Learning was not charged to the arms.** The templates cost 599,250 expansions, or 299,625 if split over two suites. Learned arms gained about 597 theorems over their last 1,000,000 expansions. At that rate, a lead of 21 is worth about 35,000 expansions, so charging either figure would erase it. The lead over random shapes would survive, because the learned median at half the budget already exceeds every random arm at the full budget.

**Version 3 still stands.** On suite A at 8,000,000 expansions, learned shapes did not meet the rule. The two results together suggest a short-range advantage that fades once the templates run out. Suite A generated that hypothesis, so only suite B tests it.

## Checks

The second evaluator tested all 17,243 checked equations without a failure. Ten had larger inputs that were partly skipped, 96 points in total, because their values grew too large to evaluate. A separate process replayed all proofs, and a second full run matched byte for byte. All three finished before any outcome was read.

```sh
cargo run --locked --release --offline --bin experiment06v4 -- suite-b run-05 run-06v4b
python3 -I scripts/verify06.py run-06v4b run-06v4b-check.tsv
sh scripts/check-06v4.sh run-05 run-06v4b
```

One full run takes about seven minutes on ten cores, so `scripts/reproduce.sh` leaves it out. The check script replays a saved run and verifies the counts above.

## Next decision

No sealed suite remains. The open question is whether learned shapes add anything beyond common ones. Answering it needs a new source of operations and a control stronger than one fixed frequent order. A new protocol should charge the cost of learning and set in advance how large a lead matters.

Until an advantage replicates, the original baseline stays the default.
