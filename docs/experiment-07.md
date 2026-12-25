# Experiment 07 — Can Axio climb, or does it stall?

**Protocol draft for review. Nothing is implemented, frozen or run** · [Roadmap](ROADMAP.md) · [Experiment 02](experiment-02.md) · [Experiment 06 results](experiment-06-v4-results.md)

If Axio repeatedly chooses its own building blocks, how far does it get before it stalls, and does the choosing rule matter?

Every number below is a design choice or a prediction unless labelled as measured.

## Why this question

Plain enumeration grows too fast to go far. **Measured:** 4,556 definitions through cost 8 and 52,755 through cost 10. The way past that is to keep a few discoveries, make them cheap to call, and search again.

Experiment 02 did this for two rounds and went from addition to multiplication to powers and factorial. It stopped there. Nobody has checked whether a third, fourth or sixth round keeps going. The loop could run out of steam at basic arithmetic, and this experiment is designed to find out and to say why.

## The loop

1. Start with zero, successor and recursion, and nothing kept.
2. Search until 20,000 definitions have been generated.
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
| No keeping | One plain search of 120,000 definitions, the loop's total | 1 |
| Hand-picked | Building blocks chosen by a person | 1 |

Ties go to the lower cost, then the lower ID.

**Laws.** For each shortlisted function, form equations over zero, successor, three variables and that function, using terms of up to five nodes. Try to prove those that hold on 0–2 with the Experiment 04 search and checker, under the same limit for every function. The prover may use theorems about functions kept earlier. Count the checked equations that are not substitution instances of one another.

**Hand-picked is a ceiling, not a discovery.** It uses human knowledge on purpose. If good choices made by a person also stall, the choosing rule is not the problem. It gets the same budget and may keep only functions that its own search has generated.

## Has it stalled?

This test uses no human names. A behavior is **new ground** if it depends on all its inputs and neither an earlier round of the same arm nor the no-keeping search reached it.

A round is **stuck** if either of these holds.

- **Dry.** It reaches fewer than 100 behaviors of new ground.
- **Flat.** Fewer than 10% of its new-ground behaviors use a function kept in the round just before, counting calls inside other functions. The loop is then recombining old blocks, not building on the latest layer.

An arm **stalls** at the first of two stuck rounds in a row, or at round 6 if only that round is stuck. Otherwise it is **still climbing** when the experiment ends. Rounds 2 to 6 are tested.

## Did it get anywhere?

An arm can keep producing new functions that are all dull, such as x+2y, then x+4y, then x+8y. So the second test asks whether it reached anything recognizable. An observer checks each arm's behaviors against a fixed list **after the arms have finished**. The list never reaches the search or the choosing rules.

| Group | Functions |
|---|---|
| Basic, all reached in Experiment 02 | Predecessor, zero test, addition, doubling, multiplication, square, cube, triangular numbers, powers of two, factorial, truncated subtraction, exponentiation, oddness |
| Comparison, all missed in Experiment 02 | Minimum, maximum, absolute difference, equality, less-than, floor of half |
| Number theory, never tested | Quotient, remainder, divisibility, greatest common divisor, primality, integer square root, Fibonacci numbers, binomial coefficients, a pairing function |

**Landmarks** are the 15 functions in the last two groups. Reaching them is what "beyond basic arithmetic" means here. Fix the exact definitions, including division by zero, before the freeze. A match must agree on 0–8.

## If it stalls, why?

| Cause | Sign | Follow-up it points to |
|---|---|---|
| **Too many blocks.** Each kept function widens the search, so the same budget reaches less depth. | The highest completed cost falls from round to round. | Drop or limit kept functions |
| **Values too large.** Fast-growing functions exhaust the evaluator. | The share of definitions that run out of fuel rises. | A better evaluator, or a different test grid |
| **Poor choices.** The rule keeps functions that lead nowhere. | Hand-picked still climbs or reaches more landmarks. | A better rule |
| **Limits of the language.** Two inputs and one recursion step may be too little. | Hand-picked stalls too, even with more budget. | Three inputs, pairs or a richer language |

Two planned follow-up runs help separate these causes. For every single-run looping arm that stalls, repeat its first stuck round with four times the budget and the same kept functions. If that round is no longer stuck, budget was a cause. Do the same for the random arm with the median landmark count.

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

## Order of work

1. Implement the loop in a new executable. Leave `src/` and earlier experiments unchanged. Round 1 must match the plain search exactly.
2. Calibrate with the hand-picked arm and two random arms whose seeds are not used later. Check run time, the round budget and the thresholds for stuck rounds. The hand-picked choices may be revised here, because that arm exists to show the ceiling.
3. If hand-picked reaches fewer than three landmarks, stop and revise the language or budget before testing any rule. No rule can be judged fairly where nothing can succeed.
4. Commit the protocol, code, settings, landmark definitions and hand-picked choices.
5. Run all arms once. Pass proof replay, an independent evaluation of the landmark matches and an identical repeat before reading outcomes.
6. Publish the result whichever way it falls.

## Known weak points

- **The landmark list is human taste.** It covers 15 functions, so differences of one or two mean little. It judges the outcome and never guides it.
- **The first two rounds are partly known.** Experiment 02 showed that keeping addition leads to multiplication. Later rounds have not been run.
- **Charging by definitions hides other costs.** Laws also needs proof search. Report proof expansions, evaluations and elapsed time for every arm.
- **Matching is not proof.** Agreement on 0–8 supports a landmark but does not prove it.
- **Six rounds is a short climb.** Still climbing at round 6 does not mean it never stalls.
