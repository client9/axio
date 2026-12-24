# Experiment 06 — Guiding search with learned structure

**Proposal** · [Roadmap](ROADMAP.md) · [Input from 05](experiment-05.md)

Does using learned templates to order a search produce more independently checked mathematics for the same computational budget?

## Freeze the comparison

Use a fresh set of operations and definition families excluded from template extraction, validation and parameter tuning. Version the exact archives, templates, candidate grammar, evaluator, checker, budgets and random seeds. Keep the operation set, allowed terms, duplicate rule and proof engine identical across arms. No new template learning during the main comparison.

For the first trial, generate the same bounded candidate pool for all arms. Tag template instances by structural matching. A template can change priority only. This isolates the value of ordering. A later trial can measure the additional effect of generating candidates directly from templates.

| Arm | Ordering |
|---|---|
| Exhaustive baseline | Increasing total size, then canonical key |
| Random control | Uniform permutation with recorded seeds |
| Structural control | Prioritize instances of the randomized templates from Experiment 05 |
| Learned guidance | Prioritize instances of learned templates by independent training support, then size and key |

Use seeds 0 through 9 for stochastic controls. Count template matching, candidate evaluation, failed attempts, proof expansions and checking. Impose common caps on each resource and report elapsed time separately. Include the cost of learning in a second accounting that spreads it over the number of applications. Give every arm the same opportunities to reuse its own checked lemmas.

## Outcomes and decision

The primary outcome is the number of new checked equations at the common stopping budget, deduplicated under shared variable renaming and side exchange. Exclude training results, reflexivity and the supplied defining recurrences. Report how many are immediate instances of earlier results. Also measure time to first proof, operations covered, proof sizes, fraction refuted, fraction unresolved and the number of proofs outside learned templates.

Publish progress curves at 10%, 25%, 50% and 100% of budget. Use paired differences by suite and show the range across seeds. A gain confined to a single arithmetic family warrants replication. A faster first proof accompanied by narrower coverage is a tradeoff to report.

Write an ordered event log of candidate IDs, priority reasons, resource charges, dispositions and proof dependencies. Verify that each arm received the same pool, that all accepted proofs replay and that deleting template priorities recovers the baseline order. Seal the primary results before applying human labels.

If guidance helps on a second untouched suite, test changes to the primitive set and cost model. If it does not, use the event log to distinguish template coverage, ranking errors and proof-search bottlenecks before changing the policy.
