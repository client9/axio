# Experiment 07 study — Can any simple measure spot useful blocks?

**Exploratory. This study makes no claim and changes no earlier result** · [Version 1 results](experiment-07-results.md) · [Version 2 results](experiment-07-v2-results.md) · [Roadmap](ROADMAP.md)

**One measure looked excellent on round one and failed completely on round two.** None of the 18 is ready to become a rule.

## Method

Two rules chosen by argument had failed, so this study compared many measures at once. The measures and the yardstick were fixed before any payoff was seen.

**Yardstick.** Keep one candidate alone, run one more full round of 60,000 definitions, and count the functions from the reference list that appear for the first time. This is the candidate's **payoff**. It was computed for all 1,096 candidates of round 1.

**Second look.** The best measure on round 1 got a single check on round 2, after keeping addition and truncated subtraction as hand-picked does. That round has 1,925 candidates. No other measure was scored there.

The second language of version 2 was not used.

## Payoffs are rare

| | Round 1 | Round 2 |
|---|---:|---:|
| Candidates | 1,096 | 1,925 |
| With any payoff | 95 | 44 |
| Average payoff | 0.10 | 0.03 |
| Best payoff | 4 | 3 |

Multiplication is the best single block in both rounds. Truncated subtraction shares second place in round 1.

**Some useful blocks pay nothing by themselves.** Zero test and triangular numbers have no payoff in round 1, and less-than has none in round 2. Hand-picked kept all three because they matter later, together with other blocks. A rule that looks one step ahead cannot see this.

## Round 1

Average payoff among each measure's first ten candidates. The best possible is 2.60 and the average candidate has 0.10.

| Measure | First ten |
|---|---:|
| **Share of newly reached functions that are not straight-line** | **1.60** |
| New order patterns reached | 0.70 |
| Not straight-line itself, then cheapest | 0.40 |
| New functions reached that are not straight-line | 0.40 |
| New order patterns, rare ones count more | 0.30 |
| New functions reached (version 2) | 0.30 |
| Three others | 0.20 each |
| Targets reached, rare ones count more | 0.10 |
| New functions reached, rare ones count more | 0.10 |
| Targets reached (version 2) | 0.00 |
| Distinct outputs (version 1) | 0.00 |

The rest scored 0.10 or less. Laws from version 1 was left out. Weighting by rarity, the idea suggested after version 2, did not help.

The leading measure put truncated subtraction first. All ten of its first choices had a payoff, though several are near copies of one another.

## Round 2

| Measure | First ten | Average candidate |
|---|---:|---:|
| Share of newly reached functions that are not straight-line | **0.00** | 0.03 |

It ranked multiplication 547th. Once truncated subtraction is kept, a great many candidates reach only functions that are not straight-line. The measure gives them all a full score and cannot tell them apart. It had learned to find the first departure from straight lines, not usefulness.

## What this suggests

- **Success on one round means little.** With 18 measures and one set of candidates, a striking winner was likely to be partly luck or specific to that round.
- **Choosing well may need more than one step of lookahead.**
- **Good blocks are scarce in what the search produces.** Fewer than one candidate in ten helps at all in round 1, and about one in forty in round 2.

The last point suggests a different route. Of the 60,000 definitions in round 1, only 1,096 give a distinct function that uses all its inputs. Most of the budget goes to repeats. If the search called only one definition of each function it had already found, the same budget could reach much deeper, and every rule would have better candidates. The risk is that two functions can agree on the grid and differ elsewhere, so merging them could lose something. [Experiment 08](experiment-08.md) proposes a test.

## Rerun it

`collect.patch` adds a `study` command to the version 2 program. Apply it to a copy, because version 2 is frozen.

```sh
git worktree add ../axio-study HEAD
cd ../axio-study
git apply scripts/study07/collect.patch
cargo run --locked --release --offline --bin experiment07v2 -- study round1
cargo run --locked --release --offline --bin experiment07v2 -- study round2 addition truncated_subtraction
python3 -I scripts/study07/measure.py round1
python3 -I scripts/study07/measure.py round2 'share of new not straight'
```

Each `study` run takes about a minute or two on ten cores.
