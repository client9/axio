# Experiment 05 — Extracting abstractions

**Proposal** · [Roadmap](ROADMAP.md) · [Input from 04](experiment-04.md) · [Output to 06](experiment-06.md)

Do patterns extracted from checked equations predict true relationships for other operations?

## Protocol

1. Freeze the theorem archive and the definitions and proof dependencies of every result. Split operations into training and evaluation families before extraction. Keep known aliases and argument renamings together. Exclude training theorems whose proofs or definitions depend on a held-out operation. Report the remaining sample size. Where independence cannot be established, label the comparison exploratory.
2. Normalize each whole equation by shared variable renaming and exchange of sides. Retain every original orientation and source proof. Try consistent relative alignments of two equations to avoid losing symmetries.
3. Compute a common pattern by anti-unification. Keep equal constructors. For different function symbols at the same arity, introduce a function placeholder and recurse over the arguments. Memoize ordered pairs of disagreements so repeated occurrences use the same placeholder. Distinguish natural-number variables from function placeholders. Initially reject incompatible tree shapes and arities.
4. Reconstruct both input equations by filling in the placeholders. Discard failed reconstructions, reflexive conclusions and duplicates. Record every support set. Require at least two independent operation families for a transferable pattern.
5. Freeze the template library. Instantiate it on unseen operations of matching arity, screen the predictions, seek counterexamples and send surviving instances to the unchanged Experiment 04 prover.

## Example for inspection

If two checked equations swap the arguments to two different binary functions, extraction might yield the following pattern.

```lisp
(= (?F $0 $1) (?F $1 $0))
```

Both occurrences must denote the same operation. The extractor receives no predefined swap pattern or human name. Instantiating the pattern supplies a conjecture. Each instance needs its own proof.

## Comparisons and acceptance

Compare extracted patterns with controls that randomly reassign variable positions while preserving arity, tree size and variable occurrence counts. Remove reflexive controls and give each arm the same number of distinct instantiation attempts and the same verification budget. Separately measure how often the controls recreate a learned template.

Save `families.tsv`, `templates.tsv`, source theorem IDs, reconstruction substitutions, rejected patterns, instantiations, counterexamples and proof outcomes. Report support by independent family, checked new instances per attempt, duplicate rate, counterexample rate and unresolved fraction. Keep discovery and transfer counts separate.

Test that repeated disagreements share one placeholder, different arities cannot unify, all support proofs replay and held-out dependencies cannot enter training. If there are too few independent operations for transfer, publish that limitation. Reserve a fresh evaluation suite for Experiment 06.
