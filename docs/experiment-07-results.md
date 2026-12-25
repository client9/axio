# Experiment 07 results — Can Axio climb, or does it stall?

[Protocol](experiment-07.md) · [Roadmap](ROADMAP.md)

**Axio stalls. Every rule that chose its own building blocks stopped making recognizable progress after the first round.** None reached a landmark. Blocks picked by a person reached 7 of 15 with the same budget. The loop and the language can climb past basic arithmetic. The rules tested here do not know what to keep.

The protocol, code and settings were committed in `0804d02` before the run.

## Result

| Question | Answer |
|---|---|
| Does the laws arm keep climbing? | **No.** It stalls at round 2. |
| Does keeping help? | **No.** Laws reached 0 landmarks. One long search with no keeping reached 1. |
| Does the choice matter, comparing laws with random? | **No.** Laws beat 0 of 20 random arms. It needed 19. |

| Arm | Landmarks of 15 | Basic of 13 | Stalls at round |
|---|---:|---:|---:|
| Laws | 0 | 9 | 2 |
| Variety | 0 | 9 | 2 |
| Usage | 0 | 9 | 2 |
| Cheapest | 0 | 9 | 2 |
| Random, 20 arms | 0 in 19 arms, 1 in one | 9 or 10 | 2 or 3 |
| No keeping | 1 | 10 | — |
| Hand-picked | 7 | 13 | Still climbing |

All arms reach the same nine basic functions in round 1, before anything is kept. The four rules added nothing from the list in five more rounds.

In the protocol's table this is the pattern "all the rules stall and hand-picked does not", which reads as **choosing is the bottleneck**. One design flaw, described below, weakens that reading without reversing it.

## Why the rules stalled

This section was examined after the outcome and is exploratory.

**Laws rewards dull functions.** Its first choice returns x+1 when y is zero and 2 otherwise. Few distinct outputs make many expressions equal, so there is a great deal to prove. That function scored 470. Addition scored 85 and ranked 21st of 100. Later rounds kept near copies, usually a function and the same function with its inputs swapped.

**The other rules failed in their own ways.**

- **Variety** kept x+4y and x+3y, then functions with larger and larger values. By round 6, 32% of its definitions ran out of fuel. I had predicted trouble with large values, but the stall came before that.
- **Usage** kept two simple selectors in round 1. After that no shortlisted function was used at all, so every score was zero and it fell back to the cheapest.
- **Cheapest** kept the identity and successor, which add nothing. Later rounds then repeated part of round 1.

**More budget did not restart the climb.** Each planned follow-up repeated the stalled round with 240,000 definitions. All five reached squares, and usage also reached floor of half. By the protocol's rule, budget was therefore a cause. But the search with no keeping reaches both functions too, so this looks like a deeper plain search and not a climb.

## A flaw in the comparison

The rules chose from the 100 cheapest new functions of each round. Hand-picked could choose from everything it had generated. This matters because a function that appears in one round never returns to a later shortlist. Multiplication first appears in round 1 at cost 9, too deep for the shortlist, so **no rule could ever have kept it**.

To measure the effect, I reran hand-picked in a scratch copy with the rules' shortlist. This run is exploratory.

| Hand-picked chooses from | Landmarks | Stalls at round |
|---|---:|---:|
| Everything generated, as planned | 7 | Still climbing |
| The 1,000 cheapest new functions | 7 | Still climbing |
| The 100 cheapest new functions, like the rules | 4 | 3 |

The short list costs the hand-picked arm three landmarks. The other four were within reach of every rule. Addition and truncated subtraction, its first two choices, were both on the first shortlist.

## What this does and does not show

- It shows that these four rules, with this shortlist and budget, do not choose useful blocks.
- It does not show that no name-free rule can. All four judge a function alone. None asks what the function makes possible.
- The result depends on a human list of 28 functions. The arms did keep finding new functions that are not on it.
- Matches agree on a finite range and are not proofs.

## Checks

All three finished before any outcome was read. A separate process replayed all 15,698 saved proofs. The Python evaluator confirmed 256 matches and tested every saved theorem on all triples 0–3 without a failure. A second full run matched byte for byte. One run takes about three minutes on ten cores, so `scripts/reproduce.sh` leaves it out.

```sh
cargo run --locked --release --offline --bin experiment07 -- run run-07
cargo run --locked --release --offline --bin experiment07 -- replay run-07
python3 -I scripts/verify07.py run-07
```

## Next decision

[Version 2](experiment-07-v2.md) tested the idea below. It [stalled as well](experiment-07-v2-results.md).

The rules here ask "what is this function like?" The better question may be **"what does having it let me reach?"** A new version could try each shortlisted function as a cheap block in a short search and keep the one that opens the most. Experiment 02 did this for single functions.

The difficulty is what to count. Counting any new function would reward dull ones again, as calibration showed. A name-free measure of worthwhile reach is the open problem.

Any new version should also fix the shortlist, by making it longer and letting unkept functions return, and hold hand-picked to the same limits.
