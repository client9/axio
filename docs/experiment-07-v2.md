# Experiment 07 v2 — Keep what makes hard things easy

**Protocol v2, frozen 2026-12-25 before the full run. Calibrated with the hand-picked arm and two spare random arms** · [Results](experiment-07-v2-results.md) · [Version 1](experiment-07.md) · [Version 1 results](experiment-07-results.md) · [Roadmap](ROADMAP.md)

If Axio keeps the functions that bring other functions within reach, does the loop climb past basic arithmetic?

Rules not mentioned here carry over from version 1. Every number is a design choice or a prediction unless labelled as measured.

## Why version 1 stalled

Its rules asked what a function is like: how many laws it has, how varied its outputs are. None asked what the function is good for. Dull functions won.

Version 2 tries each candidate out. It makes the candidate cheap, runs a short search, and looks at what that search reaches.

## What to count

Counting every new function would fail again. Keeping x+2y leads to x+4y and x+8y, which are new and dull. A candidate could always score well by producing variations of itself.

So a candidate is scored only on **targets fixed before it is tried**. The targets are functions Axio has already found, but only at great cost. A good building block makes many of those cheap.

For example, suppose multiplication and x+2y were both found late in a round. If keeping addition brings both within a short search, addition scores two. It gets no credit for x+4y unless x+4y was already a target.

This is still a stand-in for worth. Many targets will be dull too. The bet is that blocks which shorten many unrelated functions are the useful ones.

## The main rule: shortening

After each round, let T be the highest cost that the round's search completed.

1. **Targets.** Take every behavior first reached at cost T that depends on all its inputs.
2. **Candidates.** Take up to 2,000 of the cheapest behaviors found so far that depend on all their inputs and are not yet kept. Include those passed over in earlier rounds.
3. **Try each one.** Search with the kept functions and this candidate cheap. Stop after as many definitions as the round needed to complete cost T−2. Without a candidate, that search reaches no targets.
4. **Score.** Count the targets reached. Leave out the candidate itself and its swapped form.
5. **Keep two.** Keep the best. Then try the next 100 again with the first one already cheap, and keep the best of those. A near copy of the first adds little, so it should score low.

Ties go to the lower cost, then the lower ID.

## Arms

| Arm | How it chooses | Runs |
|---|---|---:|
| **Shortening**, the main rule | Most targets reached | 1 |
| New reach | The same trials, but counting every new behavior. I expect this to fail. | 1 |
| Random | Two at random from the same candidates | 20 |
| Hand-picked | The version 1 list, limited to the same candidates | 1 |
| No keeping | One plain search | 1 |

All arms choose from the same candidates. In version 1 the hand-picked arm had a wider choice than the rules, which made the comparison unfair. **Measured in an exploratory rerun:** hand-picked reaches 4 landmarks when limited to 100 candidates and 7 when limited to 1,000. That rerun did not bring back functions passed over earlier.

**Random** uses seeds 8000 to 8019.

**Trying things out costs effort.** With 2,000 candidates and a few thousand definitions each, the trials take far more searching than the loop itself. The no-keeping arm therefore gets the same total number of definitions as shortening, trials included. If a search that large does not fit in memory, reduce the trials until it does.

## Decision

Shortening **works** if all three hold.

1. It reaches at least 3 landmarks.
2. It reaches more landmarks than at least 19 of the 20 random arms. Ties count against it.
3. It reaches more landmarks than the no-keeping search with the same total effort.

The first condition is new. Random arms mostly reach none, so without it a single lucky landmark could count as success.

| Pattern | Reading |
|---|---|
| All three hold | A rule with no human knowledge can choose useful blocks in this language |
| Only the third fails | It chooses well, but plain searching does as well for the effort |
| Beats random but reaches fewer than 3 | A weak signal, not a success |
| Fails, while hand-picked still climbs | Shortening known functions is not enough to choose well |
| Hand-picked also stalls | The limits on candidates or budget are the problem |

Report the stall round, kept functions and landmarks for every arm, as in version 1.

## If it works, test it again somewhere new

I designed this rule after seeing which blocks help in this language. A success here could reflect that knowledge. So a success leads to one more test, in a language no version has run.

The new language adds a predecessor primitive, `(p e)`, and hides the iteration counter from recursion steps. Different things are then cheap and different things are hard. The rule, budgets and decision stay the same, and the hand-picked arm gets its own list.

Print nothing from a full-size search in that language before this version is frozen, apart from the hand-picked arm. If hand-picked reaches fewer than three landmarks there, choose a different language, because no rule could be judged fairly.

If the first test fails, do not run the second.

## Calibration

Only the hand-picked arm and random seeds 9000 and 9001 were examined. These figures shape the design and are not results.

| Candidates | Hand-picked landmarks | Random landmarks | Trial definitions, main rule |
|---|---:|---:|---:|
| 1,000, below cost T only (first draft) | 5 | 1 and 0 | 9,755,218 |
| 1,000, any cost | 5 | 0 and 1 | 12,707,200 |
| **2,000, any cost (adopted)** | **7** | 0 and 0 | 20,096,476 |
| 4,000, any cost | 7 | 0 and 1 | 32,486,386 |

- **The gate passes.** Hand-picked needed three landmarks and reached seven, as in version 1.
- **The first draft shut out a needed block.** "Keep x if it is below y" costs more than the later rounds complete, so it could never be a candidate. It leads to remainder and divisibility. The cost limit was dropped.
- **Equal effort fits in memory.** The no-keeping search gets 20,456,476 definitions.
- **The main rule is still unseen.** Only the total cost of its trials was read at full size. Its scores, choices and landmarks were not.

## Run the implementation

```sh
cargo run --locked --release --offline --bin experiment07v2 -- calibrate run-07v2-cal
cargo run --locked --release --offline --bin experiment07v2 -- cost
cargo run --locked --release --offline --bin experiment07v2 -- run run-07v2
python3 -I scripts/verify07.py run-07v2
python3 -I scripts/verify07v2.py run-07v2
```

`calibrate` and `cost` work only before the freeze, and `run` only after it, as set in [the settings](../experiments/experiment07v2/plan.tsv). `verify07.py` checks the matches. `verify07v2.py` rebuilds every winning trial in Python and recounts its score.

## Order of work

1. Implement version 2 as a separate executable. Leave version 1 unchanged.
2. Test the scoring on small hand-made cases. Include one where a function that only breeds variations of itself must lose to a function that shortens several targets.
3. Calibrate with the hand-picked arm and random seeds 9000 and 9001. Read target counts, run time and memory. From the main rule read only the total cost of its trials, never its scores or choices.
4. If hand-picked reaches fewer than three landmarks, stop and revise.
5. Commit the protocol, code and settings.
6. Run all arms once. Pass a repeat, the independent evaluator and a recount of the winning scores before reading outcomes.
7. Publish the result whichever way it falls.

## Known weak points

- **The first round is not blind.** In Experiment 02 a related measure, savings on held-out constructions, gave predecessor 155 and addition 137 against an average of about 42. I expect shortening to choose sensible blocks in round 1. Later rounds are the real test.
- **Targets come from the same search.** If a round finds mostly dull functions, the rule learns to make dull functions cheap.
- **It looks one step ahead.** A block that pays off only after another block is added will be missed.
- **This is the second attempt on one language and one landmark list.** Each further attempt makes a lucky success more likely, which is another reason for the second test.
