# Experiment 03 results — Discovering equations

[Protocol](experiment-03.md) · [Roadmap](ROADMAP.md) · [Proposed proof experiment](experiment-04.md)

**Axio generated conjectures for commutativity and associativity of both addition and multiplication.** In the eight-operation run, the shortlists included additive associativity and multiplicative commutativity. They missed the other two. That distinction matters for the next experiment. A proof search that sees only a shortlist cannot use a lemma that never reached it.

The generator received three variables, zero, successor and the operations chosen by Experiment 02. It received no equation templates. A separate [observer](../examples/experiment03/observer.rs) identified the familiar laws after the rankings and proof queue were written. None of the finite tests establishes a theorem.

## Read or reproduce the search

Open `run-03/main/discoveries.md` for a readable index of candidates, counterexamples and observer checks. The pilot is in `run-03/pilot/`. IDs are local to a run. To regenerate both, use fresh directory names.

```sh
cargo test --offline --all-targets
cargo run --release --offline --example experiment03 -- run-03
cargo run --release --offline --example experiment03 -- run-03-repeat
diff -r run-03 run-03-repeat
```

The release runs were byte-identical. The shared vocabulary code also reproduced Experiment 02 byte for byte. All files are deterministic. Require the root and per-run `COMPLETE` markers before using a run.

| Question | File |
|---|---|
| Which symbols were available? | `vocabulary.tsv` contains the definition archive. Only rows marked `selected=true` are callable in new terms. |
| What did Axio search? | `terms.tsv` gives every term ID, syntax, size, occurrence count and group on each grid. |
| What did each term return? | Join its group ID and grid to `observations.tsv`. The vector is stored once per group, last input varying fastest. |
| Which equations survived through 2? | `candidates.tsv` gives one representative per shared variable renaming and side exchange, its multiplicity, scores and validation result. |
| Why was an equation selected? | Each column in `rankings.tsv` lists candidate IDs in rank order. The first 100 in each column were selected. |
| Where did it fail? | `challenges.tsv` records the first 20 refutations through 2 and all shortlist checks through 5. Replay any pair by its term IDs. |
| What can the next experiment consume? | `proof_queue.tsv` contains the unlabelled survivors. Keep the corresponding vocabulary and term archive with it. |

## Measurements

| Stage | Pilot · one operation | Main · eight operations |
|---|---:|---:|
| Terms through five nodes | 308 | 9,492 |
| Groups on 0–1 | 48 | 1,062 |
| Unordered pairs agreeing on 0–1 | 1,230 | 1,021,101 |
| Pairs refuted by extending to 2 | 0 | 413,016 |
| Groups on 0–2 | 48 | 2,604 |
| Pairs agreeing on 0–2 | 1,230 | 608,085 |
| Distinct equation keys | 331 | 139,634 |
| Shortlisted by at least one policy | 327 | 1,264 |
| Shortlisted and refuted through 5 | 0 | 13 |
| Shortlisted and unresolved | 0 | 1 |
| Shortlisted and survived through 5 | 327 | 1,250 |
| Outside shortlist validation | 4 | 138,370 |

All terms completed the first two grids. No sampling of the pair pool was necessary. The main challenge refuted about 40% of the pairs that agreed through 1. Keeping a single term per initial group would have lost those distinctions.

Both runs used a five-node limit per side and 100,000 fuel units per term per triple. The optional seven-node extension would increase the main grammar to 831,900 terms before pairing. It was deferred. Distributivity requires a seven-node side and was outside this test.

## What ranking changed

Each deterministic policy chose 100 candidates. Ten uniform shuffles did the same with seeds 0–9. Every column below uses the same main candidate pool. A constant output means the two terms both produced one common value throughout 0–2, even if their syntax mentions variables.

| Policy | Survived through 5 | Refuted | Unresolved | Constant output through 2 |
|---|---:|---:|---:|---:|
| Simplicity | 98 | 2 | 0 | 21 |
| Generality | 99 | 0 | 1 | 0 |
| Compression | 100 | 0 | 0 | 75 |
| Uniform, mean per 100 | 98.9 | 1.1 | 0 | 79.3 |

Uniform survival ranged from 97 to 100. Simplicity and compression shared 32 candidates. Generality shared none with either, giving 268 distinct deterministic choices. All pilot lists had 100 survivors each. The three deterministic pilot lists jointly covered 198 equations.

**Survival alone is a weak measure of usefulness.** Of the 1,250 main survivors, 861 had constant output on the challenge grid. Only 32 of the top 100 compression choices had positive estimated savings. The zero-score tie rule admitted equal-size equations, including multiplicative commutativity. Lexical ordering can therefore decide which laws reach the prover. Keep the original ranks for analysis, but withhold them from the proof search.

| Main observer check | Term IDs | Best policy and rank | In proof queue? |
|---|---|---|---|
| x + 0 = x | 16, 1 | Compression 5 | Yes |
| x + y = y + x | 18, 21 | Compression 118 | No |
| (x + y) + z = x + (y + z) | 1503, 1063 | Generality 97 | Yes |
| x × 1 = x | 340, 1 | Simplicity 19 | Yes |
| x × 0 = 0 | 48, 0 | Compression 8 | Yes |
| x × y = y × x | 50, 53 | Compression 33 | Yes |
| (x × y) × z = x × (y × z) | 3775, 3239 | Generality 132 | No |

The observer separately checked all seven examples through 5. Those checks never change `untested` entries or append goals to the queue. Addition's commutativity reached rank 4 in the pilot. For Experiment 04, run the two frozen queues separately and compare which proofs are possible with each. Injecting a missing familiar law would compromise that comparison.

## Replay a counterexample

```sh
cargo run --release --offline --example experiment03 -- --pair main 49 1
cargo run --release --offline --example experiment03 -- --pair main 1 6493
cargo run --release --offline --example experiment03 -- --pair main 7527 7530
```

- **Terms 49 and 1.** Multiplying x by itself agrees with x for 0 and 1. At (2,0,0) the outputs are 4 and 2.
- **Terms 1 and 6493.** Candidate 59 compares x with `(f324 $0 (f324 0 $0))`. The inner result is x(x−1)/2. For x through 2 it is 0 or 1, so the outer call adds zero. At x=3 it is 3 and the outer call adds 3. The outputs are 3 and 6.
- **Terms 7527 and 7530.** Candidate 116398 applies f328 to x and either y×z or z×y. Both evaluations exhausted fuel at (1,4,4). No counterexample was found. The run leaves this candidate unresolved.

## Limits

The vocabulary came from the exploratory diversity policy in Experiment 02. The point of the comparison is to measure effects of ranking within that vocabulary. Generalization to other vocabularies remains open. This run also used the larger grid only for the frozen shortlists and separate observer checks. It cannot estimate the total number of universally valid equations.
