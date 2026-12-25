# Experiment 07 — Can Axio climb, or does it stall?

**Protocol v1, frozen 2026-12-25 before the full run. Only the hand-picked arm and two spare random arms had run at full size** · [Results](experiment-07-results.md) · [Version 2 draft](experiment-07-v2.md) · [Roadmap](ROADMAP.md) · [Experiment 02](experiment-02.md) · [Experiment 06 results](experiment-06-v4-results.md)

If Axio repeatedly chooses its own building blocks, how far does it get before it stalls, and does the choosing rule matter?

Every number below is a design choice or a prediction unless labelled as measured.

## Why this question

Plain enumeration grows too fast to go far. **Measured:** 4,556 definitions through cost 8 and 52,755 through cost 10. The way past that is to keep a few discoveries, make them cheap to call, and search again.

Experiment 02 did this for two rounds and went from addition to multiplication to powers and factorial. It stopped there. Nobody has checked whether a third, fourth or sixth round keeps going. The loop could run out of steam at basic arithmetic, and this experiment is designed to find out and to say why.

## The loop

1. Start with zero, successor and recursion, and nothing kept.
2. Search until 60,000 definitions have been generated.
3. **Shortlist** the 100 cheapest behaviors that depend on all their inputs and did not appear in an earlier round.
4. **Keep** two of them, chosen by the arm's rule. From then on a call to a kept function costs one, plus one for the function, plus its arguments, as in Experiment 02.
5. Repeat from step 2 for six rounds in total. Kept functions are never dropped.

Functions have at most two inputs. Observe behaviors on 0–5 with 100,000 fuel. All arms share round 1, because nothing has been kept yet.

## Arms

| Arm | How it chooses | Runs |
|---|---|---:|
| **Laws**, the main rule | Most separate equations proved about the function | 1 |
| Variety | Most distinct outputs, the rule that chose addition in Experiment 02 | 1 |
| Usage | Most used in the cheapest constructions of that round's new behaviors | 1 |
| Cheapest | Lowest cost | 1 |
| Random | Two at random from the shortlist | 20 |
| No keeping | One plain search of 360,000 definitions, the loop's total | 1 |
| Hand-picked | Building blocks chosen by a person | 1 |

Ties go to the lower cost, then the lower ID.

**Laws.** For each shortlisted function, form equations over zero, successor, three variables and that function, using terms of up to five nodes. Take those that hold on 0–3 with 10,000 fuel per evaluation, in order of size. Leave out single unfoldings of the definition. Try to prove each with the Experiment 04 search and checker, at 200 expansions per goal and 20,000 per function. Retry open goals while the last pass proved something, because a lemma can be larger than the goal that needs it. The prover may use theorems about functions kept earlier. The score is the number of checked equations that are not substitution instances of one another.

**Usage.** Take the cheapest construction of each behavior that is new in the round. Count calls to each shortlisted behavior, expanding called functions but not kept ones.

**Random.** Seeds 7000 to 7019.

**Hand-picked is a ceiling, not a discovery.** It uses human knowledge on purpose. If good choices made by a person also stall, the choosing rule is not the problem. It gets the same budget and may keep only functions that its own search has generated.

## Has it stalled?

An observer compares every behavior an arm generates with a fixed list of 28 named functions, described in the next section. An arm **stalls** at the first of two rounds in a row, after round 1, that reach no function on the list for the first time. Otherwise it is **still climbing** when the experiment ends.

A slow climb can pause for two rounds and then resume, so read the stall round beside the final count.

**New ground** is reported as a description only. It counts behaviors that depend on all their inputs and that neither an earlier round of the same arm nor the no-keeping search reached. It does not measure progress, because calibration showed that even random choices keep producing it.

## Did it get anywhere?

An arm can keep producing new functions that are all dull, such as x+2y, then x+4y, then x+8y. So progress is judged by whether it reaches anything recognizable. The observer checks each arm's behaviors against the list **after the arms have finished**. The list never reaches the search or the choosing rules.

| Group | Functions |
|---|---|
| Basic, all reached in Experiment 02 | Predecessor, zero test, addition, doubling, multiplication, square, cube, triangular numbers, powers of two, factorial, truncated subtraction, exponentiation, oddness |
| Comparison, all missed in Experiment 02 | Minimum, maximum, absolute difference, equality, less-than, floor of half |
| Number theory, never tested | Quotient, remainder, divisibility, greatest common divisor, primality, integer square root, Fibonacci numbers, binomial coefficients, a pairing function |

**Landmarks** are the 15 functions in the last two groups. Reaching them is what "beyond basic arithmetic" means here. A match may swap the two inputs, and a yes-or-no function may exchange 0 and 1. Results of division by zero are ignored. A match must agree on 0–30 for landmarks with one input, 0–12 for landmarks with two, and 0–8 for basic functions.

## If it stalls, why?

| Cause | Sign | Follow-up it points to |
|---|---|---|
| **Too many blocks.** Each kept function widens the search, so the same budget reaches less depth. | The highest completed cost falls from round to round. | Drop or limit kept functions |
| **Values too large.** Fast-growing functions exhaust the evaluator. | The share of definitions that run out of fuel rises. | A better evaluator, or a different test grid |
| **Poor choices.** The rule keeps functions that lead nowhere. | Hand-picked still climbs or reaches more landmarks. | A better rule |
| **Limits of the language.** Two inputs and one recursion step may be too little. | Hand-picked stalls too, even with more budget. | Three inputs, pairs or a richer language |

Two planned follow-up runs help separate these causes. For every single-run looping arm that stalls, repeat the round where it stalled with four times the budget and the same kept functions. If that round now reaches a new function on the list, budget was a cause. Do the same for the random arm with the median landmark count.

I expect variety to stall early on large values, because it favors fast-growing functions. That is a prediction, not a finding.

## Decision

Report three answers separately.

1. **Does the loop climb?** Report the stall round, or still climbing, for every arm. The headline answer is the laws arm's.
2. **Does keeping help?** Yes if the laws arm reaches more landmarks than the no-keeping search.
3. **Does the choice matter?** Yes if the laws arm reaches more landmarks than at least 19 of the 20 random arms. Ties count against it.

The other rules are descriptive. If one of them beats laws, that is a hypothesis for a later experiment.

| Pattern | Reading |
|---|---|
| Laws climbs and reaches landmarks that random does not | Axio can build mathematics in layers, and provable structure is a useful guide |
| Laws and random do about the same | Keeping something matters more than what is kept |
| Laws keeps climbing but reaches few landmarks | It produces novelty without direction |
| All the rules stall and hand-picked does not | Choosing is the bottleneck |
| Everything stalls, including hand-picked | The language or budget is the bottleneck, and better rules will not fix it |

Every row is a useful result. The last two would redirect the project.

## Calibration so far

Only the hand-picked arm and random seeds 9000 and 9001 have run. These figures shape the design and are not results.

| Setting | Hand-picked landmarks | Random landmarks |
|---|---:|---:|
| 6 rounds of 20,000, keep two | 5 of 15 | 0 and 0 |
| 6 rounds of 60,000, keep two | 7 of 15 | 0 and 0 |
| 12 rounds of 60,000, keep one | 7 of 15 | 1 and 0 |

- **The gate passes.** Hand-picked needed three landmarks. At 60,000 it reached minimum, maximum, less-than, floor of half, remainder, divisibility and the pairing function.
- **The first stall test did not work.** It counted new functions of any kind, so both random arms were still climbing at 6 rounds while reaching no landmark. They find hundreds of new behaviors in every round after the first, all built on the latest blocks. Novelty is cheap here.
- **Depth shrinks as blocks accumulate.** With hand-picked blocks and 60,000 definitions, the highest completed cost falls from 10 to 8. Tripling the budget added two landmarks. Doubling the rounds while keeping one block at a time, for twice the total budget, added none.
- **Short checks mislead.** On 0–8, one random arm appeared to reach primality and the hand-picked arm integer square root. Both matches failed on 0–30, so the check was widened.

**Adopted from this.** The budget rose from 20,000 to 60,000 definitions per round, and a stall now means two rounds without a new function from the list. The list judges stalling as well as progress. It never guides the search.

At 60,000 and two blocks per round, this rule says both random arms stall at round 2 and hand-picked does not stall. It is not perfect. With one block per round, hand-picked went three rounds without a new listed function and then reached three more, so a pause can look like a stall.

**Other rules.** Laws, variety, usage and cheapest have run only in small tests. Scoring the first shortlist of 100 functions for laws took about two seconds and 233,912 expansions, and two functions reached their limit. Only these totals were read, so the choices the rule makes are still unknown.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment07 -- calibrate run-07-cal
cargo run --locked --release --offline --bin experiment07 -- run run-07
cargo run --locked --release --offline --bin experiment07 -- replay run-07
python3 -I scripts/verify07.py run-07
```

`calibrate` works only before the freeze and `run` only after it, as set in [the settings](../experiments/experiment07/plan.tsv). `replay` checks every saved proof again. `verify07.py` is a separate evaluator for the matches and theorems. It checks basic functions only on 0–5, because large powers are slow to compute.

## Order of work

1. Implement the loop in a new executable. Leave `src/` and earlier experiments unchanged. Round 1 must match the plain search exactly.
2. Calibrate with the hand-picked arm and two random arms whose seeds are not used later. Check run time, the round budget and the stall test. The hand-picked choices may be revised here, because that arm exists to show the ceiling.
3. If hand-picked reaches fewer than three landmarks, stop and revise the language or budget before testing any rule. No rule can be judged fairly where nothing can succeed.
4. Commit the protocol, code, settings, landmark definitions and hand-picked choices.
5. Run all arms once. Pass proof replay, an independent evaluation of the landmark matches and an identical repeat before reading outcomes.
6. Publish the result whichever way it falls.

## Known weak points

- **The landmark list is human taste.** It covers 15 functions, so differences of one or two mean little. It judges the outcome and never guides it.
- **The first two rounds are partly known.** Experiment 02 showed that keeping addition leads to multiplication. Later rounds have not been run.
- **Charging by definitions hides other costs.** Laws also needs proof search. Report proof expansions, evaluations and elapsed time for every arm.
- **Laws favors two inputs.** A function of two inputs has more equations to prove than a function of one, so its score is usually higher.
- **Two choices may be near copies.** Nothing stops a rule from keeping x+y and x+y+1 in the same round.
- **Matching is not proof.** Agreement on a finite range supports a landmark but does not prove it.
- **Six rounds is a short climb.** Still climbing at round 6 does not mean it never stalls.
