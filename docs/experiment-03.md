# Experiment 03 — Discovering equations

**Pilot and main runs complete** · [Results and logs](experiment-03-results.md) · [Roadmap](ROADMAP.md) · [Previous results](experiment-02.md) · [Next proposal](experiment-04.md)

Can Axio propose equations between independently enumerated terms, find counterexamples to misleading matches and rank the surviving conjectures without receiving law templates?

The deliverable is a reproducible conjecture archive. Proof, theorem-based simplification and template extraction belong to later experiments.

## Start with a frozen vocabulary

Reproduce the diversity selection from [Experiment 02](experiment-02.md#exploratory-second-round) using the unlabelled definitions and observations. The [shared selection code](../src/vocabulary.rs) reconstructs the winners without importing any annotated logs. Freeze the selected IDs and their complete transitive definitions before constructing terms. Scope each ID to this archive. Never select by arithmetic name or import the reference panel.

| Run | Operations available in terms | Maximum nodes per term | Purpose |
|---|---|---:|---|
| Pilot | First diversity winner only | 5 | Check ordering, grouping and readable logs |
| Main | First winner and all seven second-round selections | 5 | Compare equations and rankings with a richer vocabulary |
| Extension | Same eight operations | 7 | Reach larger identities if resource estimates permit |

The current follow-up archive supplies eight binary operations. Its IDs are 39, 92, 292, 304, 320, 324, 328 and 336. Treat these as reproduction checks only. They are tied to that run. The current vocabulary excludes several familiar operations, including the separately defined unary square. Report unavailable symbols explicitly.

## Term language and enumeration

Use the existing immutable expression representation and evaluator. Work in one fixed scope of three natural-number variables, `$0`, `$1` and `$2`. Terms may ignore variables. Permit zero, variables, successor and calls to selected operations. Recursion stays inside the frozen function definitions.

For this experiment measure **term size** separately from the definition costs used in Experiments 01 and 02. Each leaf, successor and call contributes one node. Count repeated occurrences even when storage is shared. A call adds the sizes of its arguments. Both sides of an equation must independently satisfy the bound. Its ranking size is the sum of their sizes.

Emit by increasing size. At size one emit zero followed by variables in order. At greater sizes emit successors first, then calls by increasing archive ID. For a call, visit positive argument-size splits in lexicographic order and products in child ID order, last child fastest. Allow repetition. Assign a separate sequential term ID on first structural insertion. Retain swapped arguments, even for operations that look symmetric.

For B binary operations and three variables the exact number T(k) at each size follows from the root constructor. The convolution counts ordered pairs, including repeated children.

```text
T(1) = 4
T(k) = T(k−1) + B × sum(T(i) × T(k−1−i), i = 1 … k−2)
```

| Grammar | Size 1 | Size 2 | Size 3 | Size 4 | Size 5 | Total through 5 |
|---|---:|---:|---:|---:|---:|---:|
| Pilot | 4 | 4 | 20 | 52 | 228 | 308 |
| Main | 4 | 4 | 132 | 388 | 8,964 | 9,492 |

These are syntax predictions. The extension adds 42,244 terms at size six and 780,164 at size seven. Estimate storage and evaluation work before enabling it. A smaller pilot is sufficient to test the pipeline.

## From terms to conjectures

1. **Screen.** Evaluate every term on all eight triples in 0–1, last coordinate fastest. Use checked u64 arithmetic and an initial 100,000 fuel units per term per tuple. Group completed terms by exact output vector. Record the first failed tuple, cause and fuel budget for every incomplete term.
2. **Pair.** Each group of n terms represents n(n−1)/2 unordered pairs. Keep the group membership as a lossless representation of the pairs. Enumerate pairs lazily in increasing ID order. Exclude self-pairs. No reference templates guide pairing.
3. **Challenge.** Extend the complete screen to all triples in 0–2. Cache results by term and tuple for this observer. For a split, the first unequal completed tuple in lexicographic order is a counterexample. A concrete mismatch takes precedence over missing values. If no mismatch is known but a required evaluation failed, mark the pair unresolved. Only complete agreements survive.
4. **Normalize for reporting.** Assign one equation key per orbit under exchanging the two sides and consistently renaming the three variables. Try all six variable permutations and both orientations, choosing the lexicographically smallest serialized pair. Apply a single permutation to both sides. Keep original term IDs and multiplicities. Never sort the arguments of a function or rename each side separately.
5. **Rank and freeze.** Rank the distinct surviving keys using only screen and challenge data. Save each ordered shortlist before reading any larger-grid values.
6. **Validate.** Test the union of the shortlists on all triples in 0–5, including any variables absent from the terms. Use the same per-tuple fuel. Record the first counterexample or resource failure, or mark complete agreement as a surviving conjecture. Preserve untested candidates separately.

For reproducibility, use `screen_failed` for incomplete terms and distinguish `refuted`, `unresolved`, `untested` and `survived` for pairs. Report the population at every stage. When comparing partitions, restrict both to the common complete terms and show the exclusions. Comparing raw group counts alone can hide failures.

### Why grouping matters

The main grammar permits 45,044,286 unordered pairs before sampling. Store terms and partitions once. Compute pair counts from group sizes, and derive the rejected pairs from the partitions when possible. Provide a lookup by two term IDs that reconstructs the terms and any first counterexample. Materialize detailed rows for shortlisted pairs and a deterministic sample of refutations. Avoid allocating a square matrix of pairs.

Before ranking, count the surviving raw pairs. The fixed five-node protocol stops without a completion marker above one million surviving raw pairs. Both runs fit this limit. A future larger run could sample pair offsets uniformly without replacement from cumulative group sizes. Record the algorithm and seed and use the same sample for all policies.

## Comparing ranking policies

Use the same pool and up to 100 distinct keys per policy. Break ties by total size and canonical key. Keep the complete ranking data for the evaluated pool.

| Policy | Score available before validation |
|---|---|
| Uniform control | Sample without replacement using fixed seeds 0 through 9. Report the mean and range. |
| Simplicity | Prefer smaller total size. |
| Generality | Prefer more distinct variables across both sides, then more distinct common output values on 0–2. |
| Compression | Prefer greater estimated node savings on the fixed term archive after paying for both sides once. |

For compression, orient only strictly shrinking candidates whose smaller side uses no new variables. Count exact syntactic occurrences of the larger side in each original term, with no repeated rewriting. For each candidate, multiply the count by the size decrease and subtract the equation size. Score other candidates zero. This is a hypothetical saving. An unproved candidate never rewrites the search archive. Report the bias against equal-size identities and the bias of variable counts toward ignored arguments.

Compare validation survival, refutation and unresolved rates, overlap between lists and the number of distinct structures after normalization. Give raw denominators. Later, [Experiment 04](experiment-04.md) can measure proof yield and redundant consequences. [Experiment 06](experiment-06.md) tests predictive utility on independent work. Avoid using success on familiar named laws as the ranking objective.

## Examples for the observer

After the lists are frozen, check whether the following equations are expressible, proposed, shortlisted, refuted or still open. Search both orientations and shared variable renamings. Report an equation absent from a sampled pool separately from one refuted by an input.

| Observer interpretation | Example | Size of larger side | Earliest proposed grammar |
|---|---|---:|---|
| Additive identity | x + 0 = x | 3 | Pilot |
| Commutativity | x + y = y + x | 3 | Pilot |
| Associativity | (x + y) + z = x + (y + z) | 5 | Pilot |
| Multiplication by one | x × S(0) = x | 4 | Main |
| Multiplication by zero | x × 0 = 0 | 3 | Main |
| Multiplicative commutativity | x × y = y × x | 3 | Main |
| Distributivity | x × (y + z) = (x × y) + (x × z) | 7 | Extension |

Two specific checks make the evidence easy to inspect.

- **A surviving conjecture.** If the archive matches Experiment 02, `(f39 $0 $1)` and `(f39 $1 $0)` are distinct trees. Their equality should survive the larger grid if checked. The observer may validate this pair separately for a regression test without adding it to a policy's list.
- **A false conjecture.** `(f292 $0 $0)` agrees with `$0` for 0 and 1. At (2,0,0) the values are 4 and 2. Both terms must remain in the archive. This tests that a shared first sample never licenses deletion.

Identities about unary doubling, square, truncated subtraction or general exponentiation require an independently specified vocabulary extension if their named symbols are to appear. Defer them until that condition is met. The grid sufficiency argument for Experiment 01 does not cover this grammar.

## Proposed artifacts and acceptance tests

| Artifact | Contents |
|---|---|
| `config.tsv`, `vocabulary.tsv` | Source archive and dependencies, selection rule, costs, grids, fuel, limits, seeds and versions |
| `terms.tsv`, `observations.tsv` | Ordered IDs, sizes, syntax, per-grid membership, output vectors by group, failures |
| `candidates.tsv`, `rankings.tsv` | Evaluated pair IDs, normalized key, multiplicity, sampling status, policy scores, ranks and selection |
| `challenges.tsv` | Pair, grid, status, first failing or disagreeing tuple, both available values and cause |
| `summary.tsv`, `discoveries.md` | Stage counts, denominators, exclusions and row links for first matches and refutations |

Keep post-run human labels in a separate observer file. Export the unlabelled union of validated survivors and their term and definition dependencies for Experiment 04.

- Verify the two count rows, uniqueness, scope, operand order and the separation of term size from definition cost.
- On a tiny grammar compare lazy pairing with explicit all-pairs enumeration. Check pair counts before and after normalization. Confirm that `F(x,y)=F(y,x)` stays distinct from `F(x,y)=F(x,y)`.
- Replay the square counterexample. Force a fuel failure, check its classification and confirm unchanged term syntax and IDs.
- Changing validation inputs must preserve the frozen rankings. Changing observer names must preserve all unlabelled outputs. Repeat the run and compare deterministic files byte for byte.
- Publish the pilot and main reports even if familiar identities rank poorly. State which larger searches were omitted and why.
