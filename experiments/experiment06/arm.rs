//! One pass over one ordering. Replay takes costs and certificates from the
//! saved files, rechecks every proof and regenerates every row.
use super::{
    checker::Book,
    order::Arm,
    plan::Plan,
    pool::{Pool, Screen},
    search,
    syntax::Definition,
    templates::Library,
    Output, Result,
};
use std::collections::VecDeque;
use std::fmt::Write;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

pub struct Context<'a> {
    pub source: String,
    pub defs: &'a [Definition],
    pub pool: &'a Pool,
    pub library: &'a Library,
    /// Best matching template for each candidate.
    pub matches: Vec<Option<usize>>,
}

impl Context<'_> {
    pub fn support(&self) -> Vec<usize> {
        self.matches
            .iter()
            .map(|m| m.map_or(0, |t| self.library.templates[t].support))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Expansions,
    Candidates,
    Pool,
}

impl Stop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Expansions => "expansions",
            Self::Candidates => "candidates",
            Self::Pool => "pool",
        }
    }
}

/// One candidate taken from the pool.
#[derive(Clone, Copy)]
pub struct Event {
    pub candidate: usize,
    pub matched: bool,
    pub evaluations: usize,
    /// Expansions spent by the arm through the end of this event.
    pub spent: usize,
    pub nodes: usize,
    pub status: &'static str,
}

pub struct Run {
    pub name: String,
    pub events: Vec<Event>,
    pub stop: Stop,
    pub elapsed: Duration,
}

impl Run {
    pub fn spent(&self) -> usize {
        self.events.last().map_or(0, |e| e.spent)
    }
    /// Events in theorem ID order.
    pub fn theorems(&self) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(|e| e.status == "checked")
    }
}

/// Why the arm must stop before taking its next candidate, if it must.
pub fn stop(spent: usize, taken: usize, pool: usize, plan: &Plan) -> Option<Stop> {
    if spent >= plan.budget {
        Some(Stop::Expansions)
    } else if taken >= plan.candidate_limit {
        Some(Stop::Candidates)
    } else if taken >= pool {
        Some(Stop::Pool)
    } else {
        None
    }
}

struct Saved {
    costs: VecDeque<(usize, bool)>,
    blocks: VecDeque<String>,
}

impl Saved {
    fn load(dir: &Output) -> Result<Self> {
        let costs = fs::read_to_string(dir.path.join("events.tsv"))?
            .lines()
            .skip(1)
            .map(|line| {
                let f: Vec<_> = line.split('\t').collect();
                Ok((
                    f.get(6).ok_or("bad event")?.parse()?,
                    f.get(9) == Some(&"checked"),
                ))
            })
            .collect::<Result<_>>()?;
        let blocks = fs::read_to_string(dir.path.join("certificates.txt"))?
            .split_terminator("\n\n")
            .map(String::from)
            .collect();
        Ok(Self { costs, blocks })
    }
}

fn run(ctx: &Context, arm: &Arm, plan: &Plan, dir: &Output) -> Result<Run> {
    let clock = Instant::now();
    let mut saved = dir.replay.then(|| Saved::load(dir)).transpose()?;
    let mut book = Book::new(ctx.defs);
    let mut log = String::from("position\tcandidate\tsupport\ttemplate\tstratum\tevaluations\texpansions\tspent\tnodes\tstatus\ttheorem\twitness\n");
    let mut proofs = String::new();
    let mut edges = String::from("theorem\tuses\n");
    let mut events: Vec<Event> = vec![];
    let mut spent = 0;
    let reason = loop {
        if let Some(s) = stop(spent, events.len(), arm.order.len(), plan) {
            break s;
        }
        let id = arm.order[events.len()];
        let goal = &ctx.pool.candidates[id];
        let (screen, evaluations) = ctx.pool.screen(id);
        let limit = plan.goal_limit.min(plan.budget - spent);
        let old = match &mut saved {
            Some(s) => Some(s.costs.pop_front().ok_or("missing event")?),
            None => None,
        };
        let (mut cost, mut nodes, mut theorem) = (0, 0, String::new());
        let (status, witness) = match screen {
            Screen::Refuted(p, x, y) => ("refuted", format!("{p:?} {x} != {y}")),
            Screen::Unknown(p) => ("unknown", format!("{p:?}")),
            Screen::Survived => {
                let proof = if let (Some(s), Some((c, checked))) = (&mut saved, old) {
                    cost = c;
                    if checked {
                        let block = s.blocks.pop_front().ok_or("missing proof")?;
                        let (header, body) = block.split_once('\n').ok_or("missing body")?;
                        let v = header.rsplit('\t').next().unwrap_or("-");
                        let induction = (v != "-").then(|| v.parse()).transpose()?;
                        Some((induction, format!("{body}\n")))
                    } else {
                        None
                    }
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
                        proofs,
                        "06-v1\t{}\t{}\t{n}\t{id}\t{v}\n{body}",
                        ctx.source, arm.name
                    )?;
                    ("checked", String::new())
                } else if cost == limit && limit < plan.goal_limit {
                    ("truncated", String::new())
                } else {
                    ("exhausted", String::new())
                }
            }
        };
        spent += cost;
        let found = ctx.matches[id];
        let support = found.map_or(0, |t| ctx.library.templates[t].support);
        let template = found.map_or("-".into(), |t| t.to_string());
        writeln!(log, "{}\t{id}\t{support}\t{template}\t{}\t{evaluations}\t{cost}\t{spent}\t{nodes}\t{status}\t{theorem}\t{witness}", events.len(), goal.stratum)?;
        events.push(Event {
            candidate: id,
            matched: found.is_some(),
            evaluations,
            spent,
            nodes,
            status,
        });
    };
    if saved.is_some_and(|s| !s.costs.is_empty() || !s.blocks.is_empty()) {
        return Err("unused saved evidence".into());
    }
    dir.write("events.tsv", &log)?;
    dir.write("certificates.txt", &proofs)?;
    dir.write("dependencies.tsv", &edges)?;
    Ok(Run {
        name: arm.name.clone(),
        events,
        stop: reason,
        elapsed: clock.elapsed(),
    })
}

/// Arms never interact, so they can share a machine. Results keep arm order.
pub fn run_all(ctx: &Context, arms: &[Arm], plan: &Plan, dir: &Output) -> Result<Vec<Run>> {
    let dirs = arms
        .iter()
        .map(|a| dir.sub(&a.name))
        .collect::<Result<Vec<_>>>()?;
    let workers = thread::available_parallelism()
        .map_or(1, |n| n.get().saturating_sub(2))
        .clamp(1, arms.len().max(1));
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![]);
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(arm) = arms.get(i) else { break };
                let result =
                    run(ctx, arm, plan, &dirs[i]).map_err(|e| format!("arm {}: {e}", arm.name));
                done.lock().expect("arm results").push((i, result));
            });
        }
    });
    let mut done = done.into_inner().map_err(|_| "arm worker failed")?;
    done.sort_by_key(|r| r.0);
    if done.len() != arms.len() {
        return Err("missing arm result".into());
    }
    done.into_iter()
        .map(|(_, r)| r.map_err(Into::into))
        .collect()
}
