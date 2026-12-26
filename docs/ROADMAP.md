# Axio research roadmap

**Can a machine move from generating functions to discovering and using mathematical structure without being given a list of laws?** Experiments 01 and 02 established the starting point. Experiments 03–06 separate proposing an equation, proving it, extracting a pattern and using that pattern to guide a new search.

| Experiment | Status | Question | Evidence to keep |
|---|---|---|---|
| [01 · The primitive recursive search space](experiment-01.md) | Complete | What can exhaustive enumeration reach? | [Measured counts and minimum-cost arguments](../REPORT.md) |
| [02 · Reusing discoveries](experiment-02.md) | Complete | Which functions earn a cheaper call? | Vocabulary choices, search traces and arithmetic witnesses |
| [03 · Discovering equations](experiment-03.md) | [Pilot and main complete](experiment-03-results.md) | Which different terms agree, and where does agreement break? | Term archive, candidate equations, counterexamples and ranks |
| [04 · Proving conjectures](experiment-04.md) | [Pilot and main complete](experiment-04-results.md) | Can Axio find and check derivations using its own lemmas? | Replayable certificates and a dependency graph |
| [04b · Generating auxiliary lemmas](experiment-04b.md) | Complete | Can new intermediate results close open goals? | Plain retry and augmented proofs, with separate costs |
| [05 · Extracting abstractions](experiment-05.md) | [Exploratory comparison complete](experiment-05-results.md) | Which patterns recur across proved equations? | Templates, source proofs and predictions on unseen operations |
| [06 · Guiding search](experiment-06.md) | [v1 suite A uninformative](experiment-06-results.md), [v2 suite A inconclusive](experiment-06-v2-results.md), [v3 suite A does not support transfer](experiment-06-v3-results.md), [v4 suite B meets the rule, with a thin lead over common shapes](experiment-06-v4-results.md) | Do learned patterns improve discovery on fresh problems? | Budget-matched trials, including failures and negative results |
| [07 · Climbing or stalling](experiment-07.md) | [Complete. Every automatic rule stalls and hand-picked blocks climb](experiment-07-results.md). [Version 2 stalls as well](experiment-07-v2-results.md). [An exploratory study](experiment-07-study.md) found no measure ready to test | If Axio repeatedly picks its own building blocks, how far does it get before it stalls? | Kept functions, new ground per round, landmarks and causes of stalling |
| [08 · Search without repeats](experiment-08.md) | Complete. [It gets further](experiment-08-results.md): 7 landmarks against 1 | If Axio builds on only one version of each thing it finds, does the same effort get further? | Functions lost to wrong merges, depth reached and landmarks |
| [09 · The loop on a better search](experiment-09.md) | Complete. [Choosing is still the bottleneck](experiment-09-results.md). [An exploratory study](experiment-09-study.md) found no measure ready to test | Without repeats, does keeping blocks help, and does it matter which? | Landmarks for random, hand-picked and no keeping |

## One example across the roadmap

Consider the program `(rec 2 $0 (s $2))`. Its existence, usefulness and properties require different evidence.

1. **Generate.** At cost four, the enumerator emitted the program. An observer identified addition from its recurrence.
2. **Reuse.** A policy counting distinct output values selected it for a discount. Multiplication then appeared at cost six instead of nine. Under an equal definition budget the same policy reached fewer sampled behaviors overall, 630 versus 666.
3. **Conjecture.** Both searches grouped `(f39 $0 $1)` with `(f39 $1 $0)`. The pilot shortlisted the equation. In the richer vocabulary its best rank was 118, outside the top 100.
4. **Prove.** The pilot proved commutativity on a retry. Theorem 286 cites the earlier zero and successor cases, theorems 88 and 49. The main queue omitted the goal.
5. **Generalize.** Experiment 05 extracted a different pattern from four checked equations. Applying the same operation twice allowed the two trailing inputs to exchange places.
6. **Apply.** A fresh search could prioritize instances of that template and measure the additional theorems proved per budget.

Step 6 remains an illustration. None of these examples may become built-in search goals. A run that uncovers a different law, rejects a conjecture or shows no benefit from a policy is informative.

## Order of work and decision points

| Start with | Advance when | If evidence is weak |
|---|---|---|
| 03, first the small grammar and then the full vocabulary | Another process can reconstruct every shortlisted equation and replay every recorded counterexample. | Inspect collisions, failures and ranking coverage before enlarging the grammar. |
| 04, first checking and then search | Certificates replay in isolation and deliberate corruptions fail. Only checked results enter the theorem archive. | Separate missing lemmas, search limits and checker defects. Leave unproved goals open. |
| 05, first extraction and then transfer | Every template reconstructs its supporting equations. There are independent operations available for testing. | Report insufficient evidence if support comes only from aliases or a single operation. |
| 06, first a fixed comparison and then replication | A fresh suite and all budgets are frozen before comparing policies. | Report ties and losses. Keep the baseline as the default until an advantage replicates. |

Experiment 04 replayed 327 pilot and 1,117 main proofs in the reuse arms. The frozen main queue had 133 open goals. [Experiment 04b](experiment-04b.md) closed 103 more with auxiliary lemmas. Experiment 05 found 20 additional cross-family patterns. Matched transfer fell from 128 to 124 checked predictions in 434 attempts. The [Experiment 06 draft](experiment-06.md) selects two fresh suites by rule and replaces the shuffled control with one matched on size and shape. Keep the original baseline.

## Rules shared by the proposed experiments

- **Separate the observer.** Human names, reference matches and examples in these documents belong in tests and reports after selection. Do not read annotated Experiment 02 logs as search input.
- **Preserve evidence.** Keep the full syntax archive and record each filter, budget, ordering rule and failure. A number such as f39 has meaning only with its source archive. Resolve references through the stored definitions.
- **Distinguish evidence levels.** A finite match is a conjecture. One checked counterexample refutes it. A resource failure leaves it unresolved. Only a checked derivation qualifies as a theorem. A learned template proposes new conjectures.
- **Make runs reproducible.** Continue using stable Rust and the standard library offline. Save versioned settings, input identities, deterministic TSV records and a short Markdown index with links to exact rows. Mark completion only after successful writes. Keep timing separate from deterministic artifacts.
- **Keep comparisons honest.** Freeze training and evaluation splits, budgets and tie rules before scoring. Record changes made after inspecting results as exploratory. Report both total coverage and resource use.
- **Test independence.** Changing observer labels must leave search artifacts byte-identical. Rerun each fixed configuration twice. Validate archives and references before consuming them.

All future numerical defaults are proposed starting points. The documents distinguish arithmetic predictions from measurements.

## Beyond Experiment 06

Once the controls work, vary primitive sets, recursion costs, argument order and budgets one at a time. Compare operations by verified mathematical correspondence across runs. The [project context](CONTEXT.md#testing-convergence) also describes a longer-term question about whether products, subsets and quotients can emerge from the language.
