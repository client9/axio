# Experiment 04b — Generating auxiliary lemmas

**Extension v1, complete** · [Frozen baseline](experiment-04-results.md) · [Abstraction comparison](experiment-05-results.md)

Can the prover make progress on the 133 open main conjectures by discovering intermediate results outside the shortlist?

## Protocol

[Experiment 05](experiment-05.md) runs this extension between its two measurements. It first verifies the [manifest](../experiments/experiment05/frozen-04.tsv) of Experiment 04 outputs and replays the original main reuse store. The baseline is read-only. The pilot had no open goals and supplies no lemmas.

Each arm starts with a separate copy of the same 1,117 checked theorems and gets one fresh pass over the 133 remaining goals in original order. Earlier successes become available immediately. Each pass gets 10,000 expansions per goal and one million overall. The same [Experiment 04 search](../experiments/experiment04/search.rs) and [checker](../experiments/experiment04/checker.rs) enforce the original depth, term and induction limits. The plain arm retries immediately. The augmented arm first gets a separate budget for [lemma generation](../experiments/experiment05/extension.rs).

1. Enumerate all terms through four nodes over zero, successor, two variables and the eight selected binary operations. Use increasing size, successors before calls, functions in archive order, increasing left size and right argument varying fastest.
2. Group complete evaluations on the nine ordered pairs through two with 100,000 fuel per term and input. Log every term and error. Among matching pairs require the same nonempty set of variables on both sides. Exclude every original goal and duplicates under whole-equation renaming and exchange of sides. The first orientation encountered is retained.
3. Order proposals by total size then canonical text. Give each up to two passes, 10,000 cumulative expansions per proposal and one million shared across both passes. Only checked proofs enter the store. Neither patterns from Experiment 05 nor observer matches are inputs.
4. Retry the open goals. Quantify the effect on extraction using only original queue equations. Auxiliary proofs remain in the dependency graph and affect family exclusions. This keeps the training source comparable even though the prover has more lemmas.

This is an exploratory follow-up to an inspected queue. The additional generation budget is explicit. State expansions omit enumeration, evaluation, matching and checking costs.

## Results

| Measurement | Plain retry | With auxiliary lemmas |
|---|---:|---:|
| Terms enumerated | 0 | 300 |
| Lemmas proposed | 0 | 308 |
| Lemmas checked | 0 | 300 |
| Lemma search expansions | 0 | 11,161 |
| Retry expansions | 191,499 | 31,909 |
| Additional original goals proved | 3 | 103 |
| Total original goals proved | 1,120 | 1,220 |
| Original goals still open | 130 | 30 |

The augmented arm checked 280 auxiliaries on the first pass and 20 on the second. Eight remain unresolved. It recovered all three plain retry successes. Exactly 100 of the 103 proofs have an auxiliary in their transitive dependencies. These counts describe the certificates found under this ordering. They do not establish that a different search would require the same lemmas.

The augmented arm used 43,070 expansions including lemma search. The remaining 30 goals include candidate 201, multiplicative commutativity. It exhausted the bounded search after 72 expansions. No counterexample follows from that outcome.

## Inspect the evidence

Run [the paired experiment](../README.md#experiments-04b-and-05--auxiliary-lemmas-and-abstractions). Under `run-05/04b/` the `plain/` and `augmented/` stores both extend the frozen main reuse prefix, with local IDs starting at 1117. Never mix their new IDs.

- `summary.tsv` and `open.tsv` report costs and remaining original goals.
- `augmented/terms.tsv`, `matches.tsv` and `goals.tsv` record syntax, evaluation, filtering and proposal order.
- `attempts.tsv` identifies the phase, goal, expansion count, outcome, proof ID, checker nodes and original equation. In phases `aux1` and `aux2` goal IDs refer to the auxiliary queue. In `retry` they are original candidate IDs.
- `certificates.txt`, `dependencies.tsv` and `trace.tsv` hold the new proofs, edges and reconstructed conclusions. Earlier proof IDs resolve against the frozen prefix. The extension's header contains the format, source, phase, proof ID, goal ID and induction position. Rule syntax follows [04](experiment-04.md#checker-and-certificates).
