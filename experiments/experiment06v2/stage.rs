//! One stage of proof search. A measured arm first rebuilds the shared store
//! by checking its certificates again, then extends its own copy.
use super::{arm::Context, checker::Book, order::Arm, pool::Screen, search, Output, Result};
use std::collections::VecDeque;
use std::fmt::Write;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

pub struct Proof {
    pub candidate: usize,
    pub induction: Option<usize>,
    pub body: String,
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub budget: usize,
    pub goal: usize,
    pub candidates: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Finished,
    Expansions,
    Candidates,
}

impl Stop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Finished => "finished",
            Self::Expansions => "expansions",
            Self::Candidates => "candidates",
        }
    }
}

/// Finishing the list takes precedence, since nothing was cut short.
pub fn stop(spent: usize, taken: usize, available: usize, limits: Limits) -> Option<Stop> {
    if taken >= available {
        Some(Stop::Finished)
    } else if spent >= limits.budget {
        Some(Stop::Expansions)
    } else if taken >= limits.candidates {
        Some(Stop::Candidates)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
pub struct Event {
    pub candidate: usize,
    pub evaluations: usize,
    /// Expansions spent in this stage through the end of this event.
    pub spent: usize,
    pub nodes: usize,
    pub status: &'static str,
}

pub struct Run {
    pub name: String,
    pub events: Vec<Event>,
    pub proofs: Vec<Proof>,
    pub stop: Stop,
    pub elapsed: Duration,
}

impl Run {
    pub fn spent(&self) -> usize {
        self.events.last().map_or(0, |e| e.spent)
    }
    pub fn checked(&self) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(|e| e.status == "checked")
    }
}

/// Induction variable and proof body.
type Found = (Option<usize>, String);

struct Saved {
    rows: VecDeque<(usize, bool)>,
    blocks: VecDeque<String>,
}

impl Saved {
    fn load(dir: &Output) -> Result<Self> {
        Ok(Self {
            rows: fs::read_to_string(dir.path.join("events.tsv"))?
                .lines()
                .skip(1)
                .map(|line| {
                    let f: Vec<_> = line.split('\t').collect();
                    let cost = f.get(5).ok_or("bad event")?.parse()?;
                    Ok((cost, f.get(8) == Some(&"checked")))
                })
                .collect::<Result<_>>()?,
            blocks: fs::read_to_string(dir.path.join("certificates.txt"))?
                .split_terminator("\n\n")
                .map(String::from)
                .collect(),
        })
    }

    fn next(&mut self) -> Result<(usize, Option<Found>)> {
        let (cost, checked) = self.rows.pop_front().ok_or("missing event")?;
        if !checked {
            return Ok((cost, None));
        }
        let block = self.blocks.pop_front().ok_or("missing proof")?;
        let (header, body) = block.split_once('\n').ok_or("missing body")?;
        let v = header.rsplit('\t').next().unwrap_or("-");
        let induction = (v != "-").then(|| v.parse()).transpose()?;
        Ok((cost, Some((induction, format!("{body}\n")))))
    }
}

pub fn run(ctx: &Context, arm: &Arm, prior: &[Proof], limits: Limits, dir: &Output) -> Result<Run> {
    let clock = Instant::now();
    let mut saved = dir.replay.then(|| Saved::load(dir)).transpose()?;
    let mut book = Book::new(ctx.defs);
    for p in prior {
        book.check(
            &ctx.pool.candidates[p.candidate].equation,
            p.induction,
            &p.body,
        )?;
    }
    let mut log = String::from(
        "position\tcandidate\tsupport\tstratum\tevaluations\texpansions\tspent\tnodes\tstatus\ttheorem\twitness\n",
    );
    let mut text = String::new();
    let mut edges = String::from("theorem\tuses\n");
    let mut events: Vec<Event> = vec![];
    let mut proofs = vec![];
    let mut spent = 0;
    let reason = loop {
        if let Some(s) = stop(spent, events.len(), arm.order.len(), limits) {
            break s;
        }
        let id = arm.order[events.len()];
        let goal = &ctx.pool.candidates[id];
        let (screen, evaluations) = ctx.pool.screen(id);
        let limit = limits.goal.min(limits.budget - spent);
        let old = saved.as_mut().map(Saved::next).transpose()?;
        let (mut cost, mut nodes, mut theorem) = (0, 0, String::new());
        let (status, witness) = match screen {
            Screen::Refuted(p, x, y) => ("refuted", format!("{p:?} {x} != {y}")),
            Screen::Unknown(p) => ("unknown", format!("{p:?}")),
            Screen::Survived => {
                let proof = if let Some((c, proof)) = old {
                    cost = c;
                    proof
                } else {
                    let mut left = limit;
                    let found = search::search(
                        ctx.defs,
                        &goal.equation,
                        search::Arm::Reuse,
                        book.theorems(),
                        &mut left,
                    );
                    cost = limit - left;
                    found.map(|p| (p.induction, p.body))
                };
                if cost == 0 || cost > limit {
                    return Err("invalid proof cost".into());
                }
                if let Some((induction, body)) = proof {
                    let n = book.theorems().len();
                    let checked = book.check(&goal.equation, induction, &body)?;
                    nodes = checked.nodes;
                    theorem = n.to_string();
                    for d in checked.dependencies {
                        writeln!(edges, "{n}\t{d}")?;
                    }
                    let v = induction.map_or("-".into(), |i| i.to_string());
                    writeln!(
                        text,
                        "06-v2\t{}\t{}\t{n}\t{id}\t{v}\n{body}",
                        ctx.source, arm.name
                    )?;
                    proofs.push(Proof {
                        candidate: id,
                        induction,
                        body,
                    });
                    ("checked", String::new())
                } else if cost == limit && limit < limits.goal {
                    ("truncated", String::new())
                } else {
                    ("exhausted", String::new())
                }
            }
        };
        spent += cost;
        let support = ctx.matches[id].map_or(0, |t| ctx.library.templates[t].support);
        writeln!(
            log,
            "{}\t{id}\t{support}\t{}\t{evaluations}\t{cost}\t{spent}\t{nodes}\t{status}\t{theorem}\t{witness}",
            events.len(),
            goal.stratum
        )?;
        events.push(Event {
            candidate: id,
            evaluations,
            spent,
            nodes,
            status,
        });
    };
    if saved.is_some_and(|s| !s.rows.is_empty() || !s.blocks.is_empty()) {
        return Err("unused saved evidence".into());
    }
    dir.write("events.tsv", &log)?;
    dir.write("certificates.txt", &text)?;
    dir.write("dependencies.tsv", &edges)?;
    Ok(Run {
        name: arm.name.clone(),
        events,
        proofs,
        stop: reason,
        elapsed: clock.elapsed(),
    })
}

/// Apply `job` to every index on a few threads, keeping index order.
pub fn parallel<T: Send>(n: usize, job: impl Fn(usize) -> Result<T> + Sync) -> Result<Vec<T>> {
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get().saturating_sub(2))
        .clamp(1, n.max(1));
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![]);
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let result = job(i).map_err(|e| e.to_string());
                done.lock().expect("results").push((i, result));
            });
        }
    });
    let mut done = done.into_inner().map_err(|_| "worker failed")?;
    done.sort_by_key(|r| r.0);
    done.into_iter()
        .map(|(_, r)| r.map_err(Into::into))
        .collect()
}

pub fn run_all(
    ctx: &Context,
    arms: &[Arm],
    prior: &[Proof],
    limits: Limits,
    dir: &Output,
) -> Result<Vec<Run>> {
    let dirs = arms
        .iter()
        .map(|a| dir.sub(&a.name))
        .collect::<Result<Vec<_>>>()?;
    parallel(arms.len(), |i| {
        run(ctx, &arms[i], prior, limits, &dirs[i])
            .map_err(|e| format!("arm {}: {e}", arms[i].name).into())
    })
}
