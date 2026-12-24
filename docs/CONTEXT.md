# Independent mathematical rediscovery

## Project context for Codex

[Experiment 01](experiment-01.md) specifies the full-cost baseline. [Experiment 02](experiment-02.md) records the vocabulary selection trials, arithmetic witnesses and search log format. [Experiment 03](experiment-03-results.md) records the candidate equations, rankings and counterexamples. [Experiment 04](experiment-04-results.md) records checked proofs and their dependencies. [Experiment 05](experiment-05-results.md) compares abstraction before and after [auxiliary lemma generation](experiment-04b.md). Guided search remains a proposal.

The [research roadmap](ROADMAP.md) connects function discovery to [equation discovery](experiment-03.md), proofs, abstraction and guided search.

## The question that started the project

How much mathematics could a machine reconstruct from a small foundation if nobody told it which theorems to prove, which definitions to introduce or which discoveries humans consider important?

We originally considered three ways to explore this question.

| Approach | What the experiment would measure |
|---|---|
| Reconstruction with a pretrained LLM | How much mathematics a model familiar with human concepts can rebuild from foundations |
| Independent rediscovery (Experiment B) | Which functions, theorems and abstractions emerge under specified rules and search budgets |
| Historically motivated problems | How tasks such as measurement or predicting motion influence the order of discoveries |

We chose **independent rediscovery**. Experiment 01 is the first implementation of that approach. Codex can write the software. The running discovery system has no pretrained model, reference theorem library or human-supplied list of goals.

A long-term question is whether independent systems converge on similar mathematics. A reconstruction ordered by program length may differ substantially from human chronology. The choice of primitives already favors some discoveries. Giving the system primitive recursion makes repeated application of successor cheap. Any conclusion about when addition appears must identify that starting point.

## What counts as discovery?

Addition illustrates several achievements that are easy to conflate.

| Achievement | Evidence | Status in Experiment 01 |
|---|---|---|
| Generate a function | The enumerator emits a definition | Measured |
| Recognize its human meaning | An independent observer matches the definition to addition | Checked after generation |
| Select it for reuse | A general selection rule favors it over other functions | Open |
| Establish a theorem about it | A checked derivation proves commutativity | Future work |
| Discover an abstraction | The system extracts a property shared by several operations and applies it elsewhere | Future work |

The first run deliberately makes generation predictable. If the grammar contains addition at cost four, an exhaustive enumerator must reach it. The harder question is whether a system without the name “addition” would find this particular function worth retaining in a small working vocabulary.

## Why this representation

We explored a Lisp interpreter, typed lambda expressions and variable-free combinators. Combinators made enumeration simple, but even swapping two arguments required an explicit composition with projections. A future proof engine would then have to reason about individual arguments during substitution and induction.

The chosen design uses **one first-order expression representation with positional variables**. The five operations of primitive recursive arithmetic remain visible in the implementation.

| Mathematical operation | Representation |
|---|---|
| Zero | `0` |
| Successor | `(s e)` |
| Projection | `$0`, `$1`, … |
| Composition | A call to an earlier function with expressions as arguments |
| Primitive recursion | A definition with a base expression and a step expression |

The enclosing definition supplies the argument positions. Recursion occurs only at the definition boundary. These choices avoid local binders and arbitrary recursive calls. S-expressions give humans a compact way to inspect the trees. The generator builds nodes directly.

We chose dependency-free Rust for its enums and exhaustive pattern matching. Adding a new expression variant makes the compiler flag incomplete matches in the evaluator, printer and other traversals. Immutable nodes live in arenas and refer to one another by integer IDs. Sharing storage for identical syntax does not change the cost charged for repeated occurrences.

## A worked example

Consider a binary definition the generator will encounter.

~~~lisp
(rec 2 $0 (s $2))
~~~

The last input controls iteration. The base receives only the first input. The step receives the first input, the iteration index and the prior result. Thus $2 means the prior result. On inputs 3 and 4, the result starts at 3 and takes the values 4, 5, 6 and 7.

An observer can read off the equations f(x,0) = x and f(x,S(y)) = S(f(x,y)). These give the usual recursive definition of addition. No table of expected sums was needed to construct it.

Suppose the system assigned this definition the illustrative ID f7. The following construction would then be available at higher cost.

~~~lisp
(rec 2 0 (f7 $0 $2))
~~~

This iterates addition from zero, yielding multiplication. Experiment 01 charges the full cost of f7 on every call, so this construction costs nine and falls outside the default bound of six. If a later experiment makes references to selected functions cheap, this same tree could appear much earlier. That comparison motivates a fixed baseline.

## Keep observation separate from discovery

The eventual architecture has three kinds of records. Experiment 01 needs only its specified output files and independent tests.

- **Discovery records** preserve generated syntax, dependencies, cost and observations. Future versions could include proofs and the order in which lemmas became available.
- **Reference records** describe human definitions, names and characterizing properties. For now a few integration tests serve this role.
- **Correspondence records** connect discoveries to possible interpretations and record the evidence for each match. One function can have several interpretations. The nth triangular number also counts unordered pairs from a set of n+1 elements.

Information flows from the run to the observer. Reference labels and matches must never influence enumeration, pruning, cost or promotion. For the baseline, even changing the sample grid or evaluation fuel must leave the ordered sequence of definitions unchanged.

Keep three meanings of equality distinct. Structural equality permits sharing an expression node. Sample agreement permits grouping observations. Universal equality requires a mathematical argument. For example, identity and the function that returns zero at zero and one elsewhere agree on inputs 0 and 1. They disagree at 2. Discarding either definition on the smaller grid would erase evidence the larger grid can reveal.

## How to read the first run

At maximum arity two and cost six, independent enumeration predicts 273 definitions. With complete evaluations, expect 69 groups on inputs 0–1 and 108 on both 0–2 and 0–5. When the maximum input grows from 1 to 2, 34 groups split, yielding 39 additional groups. These are regression targets for the Rust implementation.

Addition itself illustrates the danger of keeping only the first match. The generator reaches `(rec 2 $0 (s $0))` before `(rec 2 $0 (s $2))`. Both cost four and agree with addition on inputs 0–1. At (1,2) the first returns 2 and the second returns 3. The observer can establish the minimum cost independently because no cheaper binary definition can return 4 at (2,2).

This small search space also gives us a way to check the observer. For these bounds, each function is affine on regions determined by which inputs are zero. The [argument in section 7](experiment-01.md#7-independent-checks-and-predictions) shows why the grid through 2 determines every such function. Given complete, correct enumeration and evaluation, the predicted 108 groups would therefore count exactly 108 mathematical functions, with arity part of identity. The proof comes from the observer. The generator neither uses nor discovers it. Larger searches will need their own justification.

The cost of composition matters even at this scale. Of 273 definitions, 138 are predicted to contain calls. The other 135 already cover 107 of the 108 behaviors. The one extra behavior is binary predecessor on the first argument, ignoring the second. The report also measures how often a step depends on its prior result and how many definitions ignore inputs. These observations give a baseline for changing the price of reuse.

Record resource failures separately. A failure to evaluate within a budget supplies no evidence of mathematical inequality or nontermination.

## Selecting a working vocabulary in Experiment 02

Experiment 02 kept the complete archive. Frequency and compression favored predecessor, while output diversity favored addition. With addition discounted, multiplication appeared at cost six. A second round selected seven more functions, including multiplication, and reached factorials and powers. The [results](experiment-02.md) distinguish the controlled comparison from the exploratory second round.

A search can reach familiar operations sooner while generating fewer different behaviors overall. Assess both outcomes. Keep a separate set of later constructions hidden during selection and measure how much each vocabulary shortens them. This avoids rewarding a policy simply because its own search produces more calls to discounted definitions.

## From functions to equations in Experiment 03

The pilot and main searches enumerated terms over frozen vocabularies and compared their output vectors. The main run refuted 413,016 apparent equations by expanding the grid from 0–1 to 0–2. A larger check left 1,250 shortlisted conjectures, including multiplicative commutativity and additive associativity. The [results](experiment-03-results.md) show how adding operations changed the ranks of familiar laws.

## Research directions after Experiment 05

### Testing convergence

Once the effect of the call price is understood, vary the primitives, recursion cost, argument conventions and search budgets separately. Look for functions that repeatedly earn a place in the vocabulary across representations. Compare them by behavior and justified mathematical correspondence, since IDs and syntax will change.

### From sampled equations to proofs

Experiment 04 used unfolding, rewriting and induction to check all 327 pilot conjectures and 1,117 of 1,250 main conjectures with lemma reuse. The pilot proved additive commutativity by combining two previously checked cases. The [proof walkthrough](experiment-04-results.md#how-commutativity-emerged) traces their dependencies.

The extension proved 103 more main goals. Twenty additional patterns met the family criterion, but the number of checked transfer predictions fell by four at equal attempt counts. The [comparison](experiment-05-results.md) separates extraction from transfer.

A proof checker must keep the induction hypothesis local to the current argument. Treating it as a theorem available at every argument would let the prover assume its conclusion. Lean could eventually check exported proofs independently.

### From proofs to concepts

Anti-unification extracts a common pattern from expressions. Two proved equations might share the following form.

~~~lisp
(= (?F $0 $1) (?F $1 $0))
~~~

Here $0 and $1 denote natural-number arguments. The repeated ?F stands for the same binary function throughout. This template could generate conjectures about other functions. Extracting it proves nothing about a new instance. Supplying a predefined commutativity template would answer a different research question.

### From arithmetic to new domains

We discussed whether products, subsets and quotients could emerge without adding them as primitives. A pairing function with recoverable coordinates can encode tuples. A characteristic function can describe a subset. An idempotent normalization function c gives both fixed points and an equivalence relation defined by c(x) = c(y).

Fractions illustrate the remaining gap. Encoding a pair (a,b) is one achievement. For positive b and d, pairs (a,b) and (c,d) represent the same rational exactly when ad = bc. The system would need to discover this relation and prove that operations respect it. Expressing the general concept of a quotient may require a richer language. Leave that decision open until the experiments establish what the current representation can discover.
