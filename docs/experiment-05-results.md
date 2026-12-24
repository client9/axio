# Experiment 05 results — Did more proofs improve transfer?

[Protocol](experiment-05.md) · [Auxiliary lemma experiment](experiment-04b.md) · [Roadmap](ROADMAP.md)

**The extra proofs increased pattern coverage, but checked transfer fell from 128 to 124 in 434 matched attempts.** The extension proved 103 of 133 open main goals. Twenty additional patterns met the structural family criterion. Under the fixed order and budget those patterns displaced some easier predictions. This is one exploratory comparison on a small, related vocabulary.

## Discovery

| Measure | Frozen 04 | With 04b |
|---|---:|---:|
| Checked original queue equations | 1,117 | 1,220 |
| Compatible oriented pairs | 6,486 | 7,334 |
| Distinct patterns with a function placeholder | 1,001 | 1,058 |
| Patterns with cross-family support | 810 | 830 |

All 810 eligible patterns remained eligible. The full archive measurement includes mixed-operation patterns and patterns retaining fixed calls. The counts do not measure independent mathematical concepts. All support substitutions reconstructed both original equations. The 300 checked auxiliary lemmas were excluded from extraction, with their dependencies retained for filtering.

### One new pattern

After inspecting Experiment 04, the observer had noticed five open instances of

```lisp
(= (?0 (?0 $0 $1) $2) (?0 (?0 $0 $2) $1))
```

The program received no such template. The augmented prover checked four of the five instances, after which extraction produced this pattern. The sources are theorem IDs 1435, 1458, 1468 and 1519, corresponding to f304, f328, f336 and f92. Three belong to family 39. They supply **two** structural families in total. The original f320 goal, candidate 87671, remains open.

In the fold holding out f324, the pattern produced a fresh prediction. It survived the 64 input triples and exhausted the isolated induction search after 74 expansions. The prediction remains unproved. See `run-05/extended/all/templates.tsv` line 176 and `extended/hold-324/learned/outcomes.tsv` line 75. This was a previously noticed example, so it cannot serve as a blind test.

## Matched transfer

A fold holds out one family and excludes its transitive proof and definition dependencies from training. Family 39 contains f39, f92, f304 and f336. The others each contain one operation. All four depend on f39. Holding out family 39 leaves no training proofs. The other folds share an underlying vocabulary, and the eight operations came from the same selection procedure.

| Held-out family | Training before → after | Eligible patterns before → after | Matched attempts per arm | Learned checked before → after | Shuffled checked before → after |
|---|---:|---:|---:|---:|---:|
| 39 | 0 → 0 | 0 → 0 | 0 | — | — |
| 292 | 190 → 268 | 94 → 107 | 58 | 23 → 21 | 21 → 19 |
| 320 | 485 → 568 | 183 → 197 | 120 | 34 → 34 | 33 → 31 |
| 324 | 848 → 944 | 488 → 503 | 128 | 20 → 21 | 19 → 19 |
| 328 | 558 → 647 | 246 → 257 | 128 | 51 → 48 | 44 → 42 |
| **Total** | | | **434** | **128 → 124** | **117 → 111** |

The learned proof rate went from 29.5% to 28.6%. The two learned prefixes shared 418 instances, all with unchanged outcomes. Among the 16 replacements, two checked, twelve were refuted and two exhausted search. They displaced six checked, six refuted and four exhausted instances. The drop of four came from the change in which equations fit in the prefix. See `comparison.tsv` and `predictions.tsv`.

## All attempts and controls

Within each archive the learned and control arms received the same number of distinct attempts per fold and identical verification limits. The extended pools admitted eleven additional attempts before matching across archives. The table below includes them. Duplicate rates use all raw assignments as the denominator. Unresolved includes proof exhaustion and evaluation failure. There were no evaluation failures.

| Archive and arm | Duplicates / raw | Checked / attempted | Refuted / attempted | Unresolved / attempted | Expansions |
|---|---:|---:|---:|---:|---:|
| Baseline learned | 58/1,011 | 128/434 | 130/434 | 176/434 | 16,618 |
| Baseline shuffled | 52/1,011 | 117/434 | 149/434 | 168/434 | 15,464 |
| Extended learned | 73/1,064 | 127/445 | 140/445 | 178/445 | 16,792 |
| Extended shuffled | 57/1,064 | 115/445 | 163/445 | 167/445 | 15,463 |

Shuffling recreated a learned pattern in 896 of 1,011 baseline cases and 912 of 1,064 extended cases. A single variable or no variables leaves little room to shuffle. The controls often made the same predictions, and only one seed was used. The observed differences do not establish a general advantage for learned guidance.

## Reproduction and next decision

Two independent offline reproductions matched byte for byte. The importer checked the frozen baseline manifest, replayed every main reuse proof and reconstructed the source graph. Separate replay checked the helper, retry and transfer certificates and regenerated the logs. Deliberate changes to a baseline dependency file and an extension proof context were rejected.

Keep 04 as the baseline and 04b as a separately measured extension. A sensible next test would use fresh, independently defined operations and report how many controls actually change a pattern. [Experiment 06](experiment-06.md) remains unrun. No fresh suite has been consumed.
