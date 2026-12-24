# Experiment 04 — Proving conjectures

**Proposal** · [Roadmap](ROADMAP.md) · [Input from 03](experiment-03.md) · [Output to 05](experiment-05.md)

Can a machine turn its own conjectures into checked theorems, including proofs that require independently discovered lemmas?

## Input and trust boundary

Use [the reproduction command](../README.md#reproduce-all-completed-experiments) or regenerate [Experiment 03 alone](experiment-03-results.md#read-or-reproduce-the-search). Check the root and per-run `COMPLETE` markers. Freeze two separate inputs, one for `run-03/pilot/` and one for `run-03/main/`. Each queue already contains the union of survivors across that run's ranking policies. Keep their IDs, goals and theorem stores separate.

| File in each run | What to load or verify |
|---|---|
| `config.tsv` | Check the format version, run mode and three-variable scope. |
| `vocabulary.tsv` | Reconstruct the definitions in ID order. Keep unselected rows needed by dependencies. Check arity, scope and backward references. |
| `terms.tsv` | Resolve each term ID to its syntax. Exclude occurrence counts and sample groups from proof search. |
| `proof_queue.tsv` | Preserve queue order. Verify both term IDs against the stored left and right syntax. Expect 327 pilot rows and 1,250 main rows, excluding headers. |

Record the source run and file versions with every certificate. Quantify all free variables over natural numbers. Use refuted pairs from `challenges.tsv` only as negative tests. Exclude rankings, observer labels and sampled outputs from the prover and checker. A finite match supplies no axiom. For example, additive commutativity reached the pilot queue only. Leave it absent from the main queue so that the vocabulary comparison remains meaningful.

Build the checker before the searcher. The checker reads only a versioned definition archive, a goal, its certificate and already checked dependencies. It reconstructs each step and recomputes its conclusion. It must work without sampled outputs or the searcher's mutable state.

| Rule | What the checker verifies |
|---|---|
| Equality | Reflexivity, symmetry, transitivity with a matching middle term and congruence at an explicit child position |
| Substitution | Consistent simultaneous replacement of variables in scope, with well-formed terms of the right arity |
| Unfolding | Exact direct body, recursive base at zero or recursive step at successor. Substitute prefix, predecessor index and recursive call in their proper slots. |
| Lemma use | Reference an earlier checked theorem and give the full instantiation and direction. |
| Natural-number induction | Check the zero case and a successor case with a fresh index. The hypothesis is local to that branch at that index, with all other parameters fixed. Discharge it on exit. |

Keep bound induction variables rigid. A substitution step must never specialize a local hypothesis at a different induction index. Reject cycles, forward references, escaping hypotheses and missing subproofs. Store proofs as acyclic graphs with explicit local contexts.

## Search and controls

Start with deterministic iterative deepening over rewrite paths. Limit intermediate term size and track visited states with their local assumptions. Try induction variables in positional order. Use only earlier checked theorems for rewriting. In a first implementation let a failed goal wait for a later pass after potential lemmas have been proved.

Compare unfolding alone, unfolding with induction, and induction with lemma reuse. Give each arm the same ordered goals and total state-expansion budget. Start with 10,000 expansions per goal, a size cap of 32 nodes per intermediate term and a shared ceiling of one million expansions per arm. Charge retries to the same ceiling. Freeze limits before scoring. Record expansions, checker work, proof size, dependencies and failures separately.

## What would count as progress?

A useful observer milestone is a proof of additive commutativity. One route uses the intermediate results 0+x=x and S(x)+y=S(x+y). Neither the target nor those lemmas may be inserted into a discovery run. Report whether each was available, attempted and checked. A hand-written proof belongs only in a checker fixture.

Publish `goals.tsv`, `attempts.tsv`, certificates, dependency edges and a readable proof trace. Distinguish checked, refuted, exhausted, unattempted and invalid-certificate outcomes. A rejected certificate is a defect to investigate. Exhaustion says nothing about truth.

Acceptance requires isolated replay of every accepted proof, rejection of deliberately corrupted certificates and evidence that no future lemma entered an earlier proof. Include a regression that tries to replace the induction index by its successor in a local hypothesis. Export only checked equations and their provenance to Experiment 05. Independent Lean replay is a possible later audit.
