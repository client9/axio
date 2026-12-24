# Experiment 06 results — Can learned templates order a search?

[Protocol](experiment-06.md) · [Roadmap](ROADMAP.md) · [Input from 05](experiment-05-results.md)

**Suite A is uninformative. One stop check failed, so no proof search ran and the question remains open.** The learned order and the ordered schedule control chose the same first 1,000 candidates of size 10. Suite B remains sealed. This says nothing about whether templates help or hurt.

The protocol, code, settings and input checksums were committed in `47da428` before suite A was generated.

## Stop checks

| Check | Measured | Required | Result |
|---|---:|---|---|
| Candidates of the largest size | 37,025 | At least 1,000 | Pass |
| Template matches in the pool | 21,651 of 42,206 (51%) | 5% to 75% | Pass |
| Overlap with the size baseline | 217 of 1,000 | At most 750 | Pass |
| Overlap with the ordered schedule control | 1,000 of 1,000 | At most 750 | **Fail** |
| Overlap with the ten random schedule controls | 209 to 229 of 1,000 | At most 750 | Pass |

The pool came from 118,602 raw pairs and 42,533 distinct equations. The unfold filter removed 327.

## Why the check failed

These figures were computed from `run-06a/pool.tsv` after the check failed. They are exploratory.

- Size 10 has 8,597 candidates with the highest support, 10. They fill 12 strata, and every candidate in those strata has support 10.
- Learned guidance orders candidates of equal support by key. The ordered control also fills each stratum by key. The two orders are therefore identical through all 8,597 candidates.
- Support takes a single value in 350 of the 366 strata of size 10. At this size it mostly ranks shapes. It rarely separates equations of the same shape.

The random schedule controls passed for a reason unrelated to templates. In the first 8,597 candidates of size 10 they differ from learned guidance only by replacing key order with random order. Beating them there would not have shown that templates help.

The weakness was present in the protocol before suite A opened. Calibration did not reveal it because the protocol kept learned orders away from the old pool. A check of support within each stratum, without any proof search, could have been run on the old operations first.

## Reproduction

A separate process replayed the run, and a second run matched byte for byte. There are no checked equations, so the independent evaluator had nothing to test.

```sh
cargo run --locked --release --offline --bin experiment06 -- suite-a run-05 run-06a
cargo run --locked --release --offline --bin experiment06 -- --replay suite-a run-05 run-06a
```

Open `run-06a/checks.tsv`, `run-06a/counts.tsv` and `run-06a/pool.tsv`.

## Next decision

The [version 2 draft](experiment-06-v2.md) takes the first choice below.

Suite A is open, so any later change makes its use exploratory. A new protocol version is needed before another comparison. It has two main choices.

1. **Test shape preference.** Accept that support ranks shapes. Compare the learned ranking of strata with random rankings of the strata of each size. This asks whether shapes learned from old operations carry over to new ones.
2. **Test choices within a shape.** Define a score that varies inside a stratum. The current support count rarely does.

Either version should check on the old operations, before the freeze, that its score separates learned guidance from every control. Suite B is the only unopened suite. The selection rule leaves three further families, so a replication would need another source of operations.
