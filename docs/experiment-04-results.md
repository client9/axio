# Experiment 04 results — Proving conjectures

[Protocol](experiment-04.md) · [Source queues](experiment-03-results.md) · [Roadmap](ROADMAP.md)

**Axio proved all 327 pilot conjectures and 1,117 of 1,250 main conjectures with lemma reuse.** The pilot proved additive commutativity on its second pass. Its proof cites two earlier theorems that cover zero and successor inputs. The main queue omitted that goal. Multiplicative commutativity reached the main prover and remains open.

## What changed with each arm?

Every arm tried every goal. The table counts checked equations once within each arm. The same goal can have certificates in several arms. Edges count distinct ordered pairs of a theorem and a directly cited lemma.

| Queue | Arm | Checked | Exhausted | Expansions | Checker nodes | Proof bytes | Edges |
|---|---|---:|---:|---:|---:|---:|---:|
| Pilot | Unfold | 97 | 230 | 3,212 | 633 | 14,053 | 0 |
| Pilot | Induction | 194 | 133 | 11,264 | 2,919 | 65,354 | 0 |
| Pilot | Reuse | 327 | 0 | 19,206 | 1,381 | 30,476 | 356 |
| Main | Unfold | 311 | 939 | 16,399 | 2,766 | 53,966 | 0 |
| Main | Induction | 405 | 845 | 85,068 | 5,241 | 107,109 | 0 |
| Main | Reuse | 1,117 | 133 | 556,180 | 9,289 | 192,215 | 1,719 |

On both queues, induction retained every unfolding success and reuse retained every induction success. Reuse added 133 pilot and 712 main proofs over induction alone. In the reuse arms, 287 pilot and 960 main certificates cited an earlier theorem. A citation shows how the prover solved the goal. It does not establish that the lemma was necessary.

The pilot reuse arm checked 286 goals on the first pass, then all 41 retries in 98 more expansions. Main checked 983 initially and another 134 of 266 retries. One first-pass failure had already spent its entire allowance. Of the 133 open main goals, eight reached 10,000 expansions across passes. The other 125 ended within that limit under the fixed path depth and rewrite rules. No arm reached its million-expansion ceiling.

These comparisons use equal ceilings. Actual costs differ substantially. Reuse also allows a retry with an enlarged theorem store. The measured gain includes both changes. The two queues differ in membership and vocabulary, so their proof rates alone cannot isolate the effect of adding operations.

## How commutativity emerged

The observer identifies f39 from `(rec 2 $0 (s $2))`. In the pilot, candidate 16 compares terms 18 and 21. The first attempt ended after 42 expansions. By the retry, the prover had established the following chain in the pilot reuse store.

| Theorem | Candidate | Equation in observer notation | Direct dependencies |
|---:|---:|---|---|
| 5 | 5 | x = 0 + x | Induction without lemmas |
| 48 | 89 | x + S(y) = S(x) + y | Induction without lemmas |
| 49 | 90 | x + S(y) = S(y) + x | 5, 48 |
| 88 | 130 | x + 0 = 0 + x | 5 |
| 286 | 16 | x + y = y + x | 49, 88 |

For theorem 286 the prover splits on x. At zero, reverse theorem 88 with y as its argument. At S(k), reverse theorem 49 with arguments y and k. Both cases close directly. The final induction node acts as a case split and never uses its local hypothesis. The inductive work appears in the earlier proofs, including theorem 49, whose step uses its hypothesis at exactly k.

The retry used eight expansions. Under `run-04/pilot/reuse/`, see `attempts.tsv` lines 18 and 329, `certificates.txt` starting at line 1779, `trace.tsv` lines 1208–1214 and `dependencies.tsv` lines 298–299. Theorem IDs follow acceptance order. A later queue candidate can support a retry only after its own proof has checked.

### Observer checks after the run

Each listed candidate was attempted in all three arms. The table lists the arms that proved it. A dash means the equation was absent from the frozen queue and therefore never attempted.

| Equation | Pilot candidate and successful arms | Main candidate and successful arms |
|---|---|---|
| 0 + x = x | 5 · induction, reuse | 138 · induction, reuse |
| S(x) + y = S(x + y) | 178 · induction, reuse | — |
| x + y = y + x | 16 · reuse | — |
| x + (y + z) = (x + y) + z | 49 · induction, reuse | 133516 · induction, reuse |
| x × y = y × x | — | 201 · none |

The suggested successor lemma was available in the pilot and checked as reuse theorem 134. It is absent from theorem 286’s dependency chain. The main prover spent 28 and 38 expansions on its two attempts at multiplicative commutativity. Failure here provides no counterexample.

## Reproduction and limits

Run `sh scripts/reproduce.sh` from the repository root. The [README](../README.md#experiment-04--proving-conjectures) gives individual commands. Open the two generated `index.md` files under `first/run-04/`. The frozen input identifiers are `03-v1/pilot/407d42d3f1e9a3f7` and `03-v1/main/9ed4f3913725aec9`.

Two fresh offline runs produced byte-identical files. A separate process replayed all 2,451 certificates per run, rebuilding each store from empty. Every dependency pointed backward. No proposal failed checking. Replacing occurrence and group columns, changing observer text and withholding rankings, challenges and observations left every output unchanged. Tests rejected corrupted certificates, including an attempted substitution of S(k) for k in a local hypothesis.

Replay uses the same Rust proof rules as online checking. It does not independently formalize those rules or verify the historical search cost. The repeated search checks the cost records. This baseline stays frozen. [Experiment 04b](experiment-04b.md) revisits its 133 open goals and [Experiment 05](experiment-05-results.md) measures transfer separately. Independent formal checking remains open.
