# Experiment 04 — Proving conjectures

**Protocol v1** · [Measured results](experiment-04-results.md) · [Roadmap](ROADMAP.md) · [Input from 03](experiment-03.md) · [Output to 05](experiment-05.md)

Can a machine turn its own conjectures into checked theorems, including proofs that require independently discovered lemmas?

The original proposal specified three arms and their size and expansion limits. Version 1 fixes the path depth, rewrite orientations, retry policy and certificate format. These choices were made before scoring. The suggested observer milestone was additive commutativity, with possible intermediate results 0 + x = x and S(x) + y = S(x + y). The prover receives none of these examples as instructions.

## Input and trust boundary

Use [the reproduction command](../README.md#reproduce-all-completed-experiments) or regenerate [Experiment 03 alone](experiment-03-results.md#read-or-reproduce-the-search). The [importer](../experiments/experiment04/input.rs) requires empty root, pilot and main `COMPLETE` files before searching. It validates both queues before creating a fresh destination. Each queue is the ordered union of survivors across that run’s ranking policies. IDs and theorem stores are local to a mode and arm.

| File in each run | Validation and use |
|---|---|
| `config.tsv` | Version 1, matching mode, three variables, maximum size five |
| `vocabulary.tsv` | 48 pilot or 385 main definitions in consecutive ID order. Retain unselected dependencies. Check positive arity through two, scope, argument counts and strictly backward calls. |
| `terms.tsv` | 308 or 9,492 distinct, scoped trees with consecutive IDs, exact sizes and selected callees. Discard occurrences and sample groups. |
| `proof_queue.tsv` | 327 or 1,250 distinct pairs in increasing candidate order. Check both IDs against their stored syntax. |

Freeze the vocabulary and queue verbatim as `vocabulary.tsv` and `goals.tsv`. Every certificate identifies its input by source format, mode and the 64-bit FNV-1a checksum of these two files concatenated in that order. This identifies the proof inputs across run directories. Replay assumes the frozen definitions and goals as given. The reproduction script also regenerates their source.

Quantify all free variables over natural numbers. No sampled output, rank, observer label or refutation enters either search or checking. A main refutation from `challenges.tsv` appears only in a negative test.

## Checker and certificates

The [checker](../experiments/experiment04/checker.rs) takes a validated equation, the [definition archive](../experiments/experiment04/syntax.rs), a certificate and the prefix of already checked equations. Its only insertion path checks the complete proof first. It shares syntax and the definition of unfolding with search. It does no matching, goal generation or evaluation.

In each arm, `certificates.txt` contains one block per theorem, separated by a blank line. The header fields are tab-separated, in order `04-v1`, source, arm, theorem ID, candidate ID and induction variable (`-` for direct proofs). Each following line is a node with context, rule and rule arguments separated by tabs. Both node IDs within a proof and theorem IDs within an arm start at zero. References must go strictly backward. Every node must contribute to the final root, whose equation must equal the requested goal in its original orientation.

| Rule and arguments | Reconstructed result |
|---|---|
| `refl t`, `sym i`, `trans i j` | t = t, reversal, or composition with identical middle terms |
| `cong i k t` | Replace child k of t by the right side of node i. The old child must equal its left side. |
| `subst i a b c` | Simultaneously replace the three free variables of node i, once per occurrence. Allowed only outside the step context. |
| `unfold t` | Instantiate the direct body, recursive base at zero or step at successor. The step receives the prefix, predecessor index and call at that predecessor. |
| `lemma n lr/rl a b c` | Instantiate earlier theorem n with all three terms and orient the equation as specified. |
| `ih` | The goal at the fresh index, with every other parameter fixed. Valid only in the step. |
| `induct i j` | Discharge the base and step after checking their exact conclusions. |

A direct proof has only `root` nodes. A single induction on position k uses `base` for the goal with zero at k and `step` for the goal with `(s $3)` at k. The fresh index `$3` exists only in the step. Within each context references stay local. Only the root induction rule may consume the two branch conclusions. Blocking all local substitution in the step also prevents specializing derivatives of the hypothesis. Previously checked universal lemmas can still be instantiated there. The checker enforces the 32-node limit on each side of every node.

## Search and controls

Run [the search](../experiments/experiment04/search.rs) independently for each mode and arm. All arms start empty, follow the same queue and receive equal ceilings. There is no transfer across arms or modes.

| Arm | Rules available | Passes |
|---|---|---|
| `unfold` | Defining equations only, under arbitrary term contexts | One |
| `induction` | Also one induction and exact local hypothesis rewrites | One |
| `reuse` | Also earlier checked lemmas in the same arm | One plus one retry of still open goals with budget left, in original order |

1. Try the direct equation. On failure where induction is enabled, try each occurring variable in positional order. Solve the base before the step. Each obligation has its own visited states and rewrite cache.
2. Use depth-first iterative deepening from one through **six rewrites per path**, separately for each obligation. A state is an ordered pair of terms. Equal sides succeed immediately. Within one depth iteration skip a pair already expanded with at least as much depth remaining. Clear that table between iterations.
3. Rewrite the left side first, then the right. At a term try unfolding, the exact hypothesis in either direction, then lemmas in theorem order, left-to-right before right-to-left. Visit children in positional order after the root. Keep the first route to each distinct changed term. Hash tables provide lookup only.
4. A lemma pattern must start with a call or successor, bind every output variable, and never increase size either syntactically or after instantiation. Match repeated variables consistently. Supply zero for unused slots. Unfolding and the hypothesis may grow terms up to the common cap.
5. Charge one expansion per visited unequal state with positive depth that passes the visited check, including repeated work across iterations. Allow **10,000 expansions per goal**, cumulative across all branches and passes, and **1,000,000 per arm per mode**. Limit each intermediate term to **32 nodes**. Expansions measure states, not the number or cost of pattern matches. A retry spends the remaining allowance. Control arms have no new information for a retry.
6. Translate a successful path into primitive nodes and replay it before promotion. Log a rejected proposal as `invalid-certificate`, retain its body and error, and stop without marking the run complete.

## Evidence and handoff

Each mode has `config.tsv`, the frozen input files and `index.md`. Each arm has the following records.

| File | Contents |
|---|---|
| `attempts.tsv` | Pass, candidate, expansions, status, optional theorem ID, checker node visits, proof body bytes and distinct dependency count |
| `outcomes.tsv` | One final status per goal with cumulative cost and any theorem ID |
| `theorems.tsv` | Only checked equations, including original IDs, orientation, pass and induction position |
| `dependencies.tsv` | One edge per distinct directly cited earlier theorem |
| `certificates.txt`, `trace.tsv` | Proof instructions and the checker’s reconstructed equation at every node |

`checked` requires successful replay. `exhausted` means the bounded search returned no proof. `unattempted` means no arm budget remained. `refuted` requires a counterexample and stays in Experiment 03’s challenges, outside the survivor queues. No search failure changes the truth status of a conjecture.

Require all completion markers. The separate `--replay` process uses the saved inputs, attempt schedule and proof blocks without invoking search or reading Experiment 03. It checks budget accounting, reconstructs each theorem store from empty and compares all derived records. Reproduction checks expansion counts by rerunning search. [Negative tests](../experiments/experiment04/checker/tests.rs) include replacing the induction index by its successor, and [archive tests](../experiments/experiment04/tests.rs) corrupt saved evidence.

For Experiment 05 use only a replayed arm’s `theorems.tsv` with its mode, configuration, definitions, certificates and dependency edges. Preserve the separate stores and check transitive dependencies before splitting operation families. Independent Lean checking remains open.
