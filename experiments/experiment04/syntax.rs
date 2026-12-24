//! Small, owned trees at the certificate boundary. No evaluator or sample data.
use super::Result;
use std::fmt;

pub const WIDTH: usize = 3;
pub const SIZE: usize = 32;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Head {
    Zero,
    Var(usize),
    Succ,
    Call(usize),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Term(pub Head, pub Vec<Term>);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Equation(pub Term, pub Term);

pub struct Definition {
    pub(crate) arity: usize,
    pub(crate) body: Term,
    pub(crate) step: Option<Term>,
    pub selected: bool,
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Head::Zero => return write!(f, "0"),
            Head::Var(i) => return write!(f, "${i}"),
            Head::Succ => write!(f, "(s")?,
            Head::Call(i) => write!(f, "(f{i}")?,
        }
        for child in &self.1 {
            write!(f, " {child}")?;
        }
        write!(f, ")")
    }
}

impl Term {
    pub fn var(i: usize) -> Self {
        Self(Head::Var(i), vec![])
    }

    pub fn zero() -> Self {
        Self(Head::Zero, vec![])
    }

    pub fn size(&self) -> usize {
        1 + self.1.iter().map(Self::size).sum::<usize>()
    }

    pub fn uses(&self, i: usize) -> bool {
        self.0 == Head::Var(i) || self.1.iter().any(|x| x.uses(i))
    }

    pub fn available(&self, defs: &[Definition]) -> bool {
        !matches!(self.0, Head::Call(i) if !defs[i].selected)
            && self.1.iter().all(|x| x.available(defs))
    }

    // Simultaneous: never descend into a replacement.
    pub fn apply(&self, args: &[Self]) -> Self {
        if let Head::Var(i) = self.0 {
            return args[i].clone();
        }
        Self(self.0, self.1.iter().map(|x| x.apply(args)).collect())
    }

    pub fn unfold(&self, defs: &[Definition]) -> Option<Self> {
        let Head::Call(i) = self.0 else { return None };
        let def = &defs[i];
        let Some(step) = &def.step else {
            return Some(def.body.apply(&self.1));
        };
        let (count, prefix) = self.1.split_last()?;
        match count.0 {
            Head::Zero => Some(def.body.apply(prefix)),
            Head::Succ => {
                let mut args = prefix.to_vec();
                args.push(count.1[0].clone());
                let previous = Self(self.0, args.clone());
                args.push(previous);
                Some(step.apply(&args))
            }
            _ => None,
        }
    }
}

impl Equation {
    pub fn apply(&self, args: &[Term]) -> Self {
        Self(self.0.apply(args), self.1.apply(args))
    }

    pub fn case(&self, i: usize, term: Term) -> Self {
        let mut args: Vec<_> = (0..WIDTH).map(Term::var).collect();
        args[i] = term;
        self.apply(&args)
    }

    pub fn bounded(&self) -> bool {
        self.0.size() <= SIZE && self.1.size() <= SIZE
    }
}

// Parse the canonical archive spelling, consuming exactly one tree per field.
struct Parser<'a> {
    rest: &'a str,
    defs: &'a [Definition],
    remaining: usize,
}

impl<'a> Parser<'a> {
    fn take(&mut self, token: &str) -> bool {
        if let Some(tail) = self.rest.strip_prefix(token) {
            self.rest = tail;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: &str) -> Result<()> {
        if !self.take(token) {
            return Err(format!("expected {token:?} before {:?}", self.rest).into());
        }
        Ok(())
    }

    fn number(&mut self) -> Result<usize> {
        let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        let value = self.rest[..n].parse::<usize>()?;
        self.expect(&value.to_string())?;
        Ok(value)
    }

    fn term(&mut self, width: usize) -> Result<Term> {
        self.remaining = self.remaining.checked_sub(1).ok_or("term too large")?;
        if self.take("0") {
            return Ok(Term::zero());
        }
        if self.take("$") {
            let i = self.number()?;
            if i >= width {
                return Err("unbound variable".into());
            }
            return Ok(Term::var(i));
        }
        let (head, arity) = if self.take("(s") {
            (Head::Succ, 1)
        } else {
            self.expect("(f")?;
            let id = self.number()?;
            (
                Head::Call(id),
                self.defs.get(id).ok_or("unknown function")?.arity,
            )
        };
        let mut children = vec![];
        for _ in 0..arity {
            self.expect(" ")?;
            children.push(self.term(width)?);
        }
        self.expect(")")?;
        Ok(Term(head, children))
    }

    fn finish(&self) -> Result<()> {
        if !self.rest.is_empty() {
            return Err("trailing syntax".into());
        }
        Ok(())
    }
}

pub fn parse(text: &str, defs: &[Definition], width: usize) -> Result<Term> {
    let mut p = Parser {
        rest: text,
        defs,
        remaining: SIZE,
    };
    let term = p.term(width)?;
    p.finish()?;
    Ok(term)
}

pub fn definitions(text: &str) -> Result<Vec<Definition>> {
    let mut lines = text.lines();
    if lines.next() != Some("function\tselected\tdefinition") {
        return Err("bad vocabulary header".into());
    }
    let mut defs = Vec::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, selected, rest] = fields.as_slice() else {
            return Err("bad definition row".into());
        };
        if id.parse::<usize>()? != defs.len() {
            return Err("out of order definition".into());
        }
        let mut p = Parser {
            rest,
            defs: &defs,
            remaining: SIZE,
        };
        let recursive = p.take("(rec ");
        if !recursive {
            p.expect("(def ")?;
        }
        let arity = p.number()?;
        if !(1..=2).contains(&arity) {
            return Err("unsupported archive arity".into());
        }
        p.expect(" ")?;
        let body = p.term(arity - usize::from(recursive))?;
        let step = if recursive {
            p.expect(" ")?;
            Some(p.term(arity + 1)?)
        } else {
            None
        };
        p.expect(")")?;
        p.finish()?;
        defs.push(Definition {
            arity,
            body,
            step,
            selected: selected.parse()?,
        });
    }
    Ok(defs)
}
