# Experiment 05 — Extracting abstractions

**Protocol v1** · [Results](experiment-05-results.md) · [Roadmap](ROADMAP.md) · [Frozen input](experiment-04.md) · [Extension](experiment-04b.md) · [Output to 06](experiment-06.md)

Do patterns extracted from checked equations predict true relationships for other operations? Does improving proof coverage increase the number of useful predictions?

The proposal called for anti-unification, independent operation families, reconstruction checks, variable-shuffle controls and a fresh prover for transfer. Version 1 fixes the following choices in the [run settings](../experiments/experiment05/plan.tsv). The comparison is exploratory. The original queue and some open equations had already been inspected. No observer example or law is supplied to the extractor.

## Freeze and split

1. Match all 53 Experiment 04 output files against their [FNV-1a checksums](../experiments/experiment05/frozen-04.tsv). Require completion markers. Consume only `main/reuse` and its source definitions and goals. [Replay](../experiments/experiment05/archive.rs) every imported certificate in order and recompute the dependency edges. Use the pilot and other arms only for the baseline integrity check.
2. Build operation families before extraction. [Group](../experiments/experiment05/language.rs) selected definitions with the same syntax after removing successor nodes from bodies, base cases and steps. Also join operations whose grids through three agree under either argument order. Take the transitive closure and identify each family by its lowest function ID. Grid agreement is a conservative reason to keep operations together. It supplies no proof of equality.
3. For each proof, collect operations in the conclusions of all proof nodes, every explicit argument in the certificate, all referenced proofs transitively and all defining bodies recursively. Save these sets. For each held-out family remove every training proof whose set intersects the family. Include only original queue theorems. Always repeat extraction from the filtered proofs. A separate full-archive extraction measures discovery only.
4. Run the baseline measurement, then [04b](experiment-04b.md), then the same measurement on the augmented archive. No transfer proof or prediction enters 04b or a training set. Operations share lower-level definitions, and the original discovery process used the whole vocabulary. The split controls direct and transitive proof dependencies, without establishing statistical independence.

## Extract and reconstruct

The [extractor](../experiments/experiment05/pattern.rs) tries both orientations of each equation. Rename variables by first occurrence across the entire oriented equation. This uniquely aligns compatible variable positions, including repeated variables. Preserve the original proof ID, orientation, inverse renaming and ordered call list. Index by the resulting tree shape with function IDs erased. Discard pairs with different constructors, arities, variable positions or repeated-variable structure.

Compare different source theorems within a shape. Keep equal call heads fixed. At a disagreement introduce a function placeholder such as `?0` and memoize the **ordered** pair of function IDs across both sides. Visit arguments in position order. Natural-number variables such as `$0` remain separate from function placeholders.

Instantiate both substitutions, undo the recorded alignments and require exact reconstruction of both source equations. A failure aborts the run. Original goals must have distinct sides. An identically reflexive pattern cannot reconstruct such a goal. Drop pairs with no disagreements. Renumber holes by first occurrence and keep the lexically smaller orientation. Merge duplicate patterns, retaining all source alignments and bindings. A template qualifies for transfer when at least one supporting alignment crosses family boundaries at every disagreement. Multiple alignments of one pair are evidence about reconstruction, not independent repetitions.

## Transfer and control

Freeze the filtered template library before scoring each fold. Produce one control per eligible pattern by shuffling its whole list of natural-variable occurrences with Fisher–Yates. Use SplitMix64 starting from the 64-bit FNV-1a checksum of the canonical template with seed zero, taking each draw modulo the remaining length. This preserves tree size, arities and each variable's occurrence count. Record how often the normalized control is itself in the learned library. Keep those collisions.

For each arm, instantiate every placeholder with a held-out binary function. Enumerate assignments with replacement and the lowest numbered hole varying fastest. Discard reflexive instances, all original queue members, the entire prospective 04b auxiliary grammar and duplicates modulo variable renaming and side exchange. The auxiliary exclusion uses only the size and variable-set rule, even for equations that would fail screening.

Rank distinct instances by increasing FNV-1a of the normalized equation, breaking ties by lexical key. Take the same prefix **length** in both arms, the smaller available count capped at 128 per fold. The paired before/after comparison takes the shorter prefix across both archives for each fold. An empty fold supplies no transfer evidence.

- Screen each instance on all triples through three in lexical order with 100,000 fuel per side and input. Retain the first unequal completed pair. Otherwise a resource failure leaves the instance unknown.
- Pass survivors to the unchanged Experiment 04 induction arm with 10,000 expansions per goal, six rewrites per path and 32 nodes per term. Transfer proofs cannot cite lemmas. This isolates predictions from previous attempts.
- Count checked instances per distinct attempt, refutations, evaluation failures and proof exhaustion separately. An attempted instance is new relative to the original queue and auxiliary grammar. Experiment 03 could have enumerated it outside the shortlist.

## Read or replay the run

Use the [README commands](../README.md#experiments-04b-and-05--auxiliary-lemmas-and-abstractions). The driver requires a fresh destination for generation. Use only a run with the root `COMPLETE` marker. Replay takes both archives, recomputes the split, extraction, proposals, screening and logs, and checks the saved certificates without searching. Repeating the search independently verifies expansion counts.

| Path under `run-05/` | Evidence |
|---|---|
| `index.md`, `config.tsv`, `frozen-04.tsv`, `families.tsv` | Run index, settings, input identities and family assignments with definition dependencies |
| `baseline/`, `extended/` | Original and augmented measurements. Each has `provenance.tsv`, full discovery in `all/`, separate `hold-ID/` folds and `summary.tsv`. |
| Each extraction directory | `alignments.tsv` groups orientations by shape. Cross-shape pairs are implicitly rejected and counted in `pairs.tsv`. `rejected.tsv` records compatible pairs that fail a filter. `support.tsv` gives reconstructions. `templates.tsv` includes ineligible patterns and the source proof sets. |
| Each fold's `learned/` and `control/` | `instances.tsv` records assignments, control collisions and filters. `outcomes.tsv` gives normalized keys, original syntax, counterexamples or errors. Witnesses use the original syntax. Attempts, certificates, traces and dependencies cover the survivors. |
| `04b/` | Separate plain and augmented proof searches |
| `changes.tsv`, `comparison.tsv`, `predictions.tsv` | Full-library changes, matched proof counts and the equations entering and leaving the matched prefixes |

Tests cover repeated disagreements, ordered substitutions, shared renaming, incompatible arities, alias grouping and indirect held-out dependencies. Preserve a fresh evaluation suite for Experiment 06. Do not use these folds to claim independent replication.
