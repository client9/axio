# Experiment 09 study — Can anything name-free spot a useful block?

**Exploratory. This study makes no claim and changes no earlier result** · [Experiment 09 results](experiment-09-results.md) · [Experiment 07 study](experiment-07-study.md) · [Roadmap](ROADMAP.md)

**No measure is good enough to become a rule.** The best of 22 is a filter that skips straight-line functions and then takes the cheapest. It did a little better than average on held-back situations and far worse than the best possible choices.

## Method

The measures and scoring were fixed before any payoff was seen.

**Payoff.** Keep one candidate, search for 60,000 units, and count functions on the reference list that appear for the first time. Leave out any that the same search finds without the candidate. This covers the 15 landmarks and 13 basic functions.

**Payoff with pairs.** Some blocks only help together. The 200 cheapest candidates were each paired with the five candidates of highest payoff. Count what the pair reaches and neither reaches alone, and add the best pair to the candidate's own payoff.

**Five situations**, each with 2,000 candidates from Experiment 09's loop:

| Use | Situation | Candidates that pay alone |
|---|---|---:|
| Picking | Round 1, nothing kept | 22 |
| Picking | Hand-picked, round 3 | 100 |
| Held back | Hand-picked, round 2 | 75 |
| Held back | Hand-picked, round 4 | 3 |
| Held back | Random seed 9000, round 3 | 10 |

The three measures with the best worst-case score on the picking situations were checked once on the others. Ties are averaged, so list order cannot help.

**The 22 measures** cover the function itself, such as cost, work, laws and shape; its place in what was found, such as how many ways it was found and how often it is used; and what a trial with it reaches, such as new or cheaper functions, with several weightings.

## Useful blocks are very rare

Of 10,000 candidates, 210 pay alone. That is about 2 in 100. Cost says little: 2.8% of candidates with cost 9 pay, and 1.5% of those with cost 8. Cost 4 does best at 8%, but that is 5 of 60.

This explains why random keeping failed. At that rate, ten random picks have only about a one in five chance of including a block that pays at all. The rare good ones are familiar: truncated subtraction and multiplication in round 1, and forms of remainder and divisibility.

## Picking

Average payoff of each measure's first ten choices.

| Measure | Round 1 | Round 3 |
|---|---:|---:|
| Not straight-line, then cheapest | 0.42 | 0.17 |
| Uses × saving | 0.20 | 0.30 |
| Uses × ways found | 0.20 | 0.20 |
| Average candidate | 0.02 | 0.05 |
| Best possible | 2.50 | 1.60 |

How many ways a function was found, by itself, scored 0 in both. So did the number of new functions reached. The leading measure of the Experiment 07 study, the share of new functions that are not straight-line, scored 0.30 and 0.10.

## Held back

| Measure | Round 2 | Round 4 | Random loop |
|---|---:|---:|---:|
| Not straight-line, then cheapest | 0.19 | 0.00 | 0.11 |
| Uses × saving | 0.10 | 0.00 | 0.00 |
| Uses × ways found | 0.10 | 0.00 | 0.00 |
| Average candidate | 0.04 | 0.00 | 0.01 |
| Best possible | 1.90 | 0.30 | 1.90 |

Ten random candidates would match the first measure about 8 times in 100 in round 2 and 4 times in 100 in the random loop. That is a hint and no more. Round 4 had almost nothing to find and says little.

Even if the hint is real, the filter picks a paying block about once in five to ten tries. Experiment 09 keeps ten blocks in all.

Adding pairs did not change the picture. The first measure scored 0.19, 0.00 and 0.19 on the held-back situations.

## What this suggests

Two studies have now tried 40 measures, some of them related. None reliably separates useful blocks from dull ones. This does not prove that no such measure exists, but the simple ideas are used up.

There may be a reason. **"Useful" here means useful for reaching functions people care about.** Nothing in the language marks those functions as special. Without some goal, a machine may have no way to know that remainder matters more than thousands of other functions of the same size.

That points to a choice about direction more than another score:

1. **Give the machine a goal that is not a list of names**, for example answering questions about its own functions, and keep the blocks that help it answer them.
2. **Accept a small amount of human guidance**, and measure how little is enough.
3. **Drop choosing and search deeper**, with a more efficient search.

## Limits

- Payoff uses one list of 28 functions and one trial size.
- Four of the five situations follow the hand-picked arm.
- Pairs were tried for only 200 candidates and five partners.

## Rerun it

Apply the patch to a copy, because Experiment 09 is frozen. All five tables took about 50 minutes on ten cores.

```sh
git worktree add ../axio-study HEAD
cd ../axio-study
git apply scripts/study09/collect.patch
cargo run --locked --release --offline --bin experiment09 -- study hand 1 h1.tsv
cargo run --locked --release --offline --bin experiment09 -- study hand 3 h3.tsv
cargo run --locked --release --offline --bin experiment09 -- study hand 2 h2.tsv
cargo run --locked --release --offline --bin experiment09 -- study hand 4 h4.tsv
cargo run --locked --release --offline --bin experiment09 -- study 9000 3 r3.tsv
python3 -I scripts/study09/measure.py pick h1.tsv h3.tsv
python3 -I scripts/study09/measure.py check h2.tsv h4.tsv r3.tsv -- 'not straight, then cheapest' 'uses x saving' 'uses x ways found'
```
