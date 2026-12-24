use super::Result;
use axio::{vocabulary::frozen_vocabulary, Arena, EvalError, Expr, ExprId, FuncId};
use std::collections::HashMap;

pub const FUEL: u64 = 100_000;
pub const PERMS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
pub type Value = std::result::Result<u64, EvalError>;

pub struct Term {
    pub expr: ExprId,
    pub text: String,
    pub size: usize,
    pub variables: u8,
    pub uses: usize,
    pub renamed: [usize; 6],
}

pub struct Language {
    pub arena: Arena,
    pub vocabulary: Vec<FuncId>,
    pub terms: Vec<Term>,
}

impl Language {
    pub fn new(pilot: bool) -> Result<Self> {
        let (mut arena, vocabulary) = frozen_vocabulary(pilot)?;
        if vocabulary.iter().any(|&f| arena.definition(f).arity() != 2) {
            return Err("expected binary vocabulary".into());
        }
        let mut layers = vec![Vec::new(); 6];
        layers[1].push(arena.intern(Expr::Zero)?);
        for j in 0..3 {
            layers[1].push(arena.intern(Expr::Var(j))?);
        }
        for k in 2..=5 {
            let mut out = Vec::new();
            for &x in &layers[k - 1] {
                out.push(arena.intern(Expr::Succ(x))?);
            }
            for &f in &vocabulary {
                for i in 1..k - 1 {
                    for &x in &layers[i] {
                        for &y in &layers[k - 1 - i] {
                            out.push(arena.intern(Expr::Call(f, Box::new([x, y])))?);
                        }
                    }
                }
            }
            layers[k] = out;
        }
        let mut index = HashMap::new();
        let mut terms = Vec::new();
        for (size, layer) in layers.into_iter().enumerate() {
            for expr in layer {
                assert!(index.insert(expr, terms.len()).is_none());
                terms.push(Term {
                    expr,
                    text: arena.expression_text(expr),
                    size,
                    variables: 0,
                    uses: 0,
                    renamed: [0; 6],
                });
            }
        }
        // Resolve renamings by structure, bottom up. All six variants were
        // independently emitted, even when some permutations fix the term.
        for i in 0..terms.len() {
            let expr = terms[i].expr;
            let variables = match arena.expr(expr) {
                Expr::Zero => 0,
                Expr::Var(j) => 1 << j,
                Expr::Succ(x) => terms[index[x]].variables,
                Expr::Call(_, args) => args
                    .iter()
                    .fold(0, |mask, x| mask | terms[index[x]].variables),
            };
            terms[i].variables = variables;
            for (p, permutation) in PERMS.iter().enumerate() {
                let rename = |x: &ExprId| terms[terms[index[x]].renamed[p]].expr;
                let other = match arena.expr(expr) {
                    Expr::Zero => Expr::Zero,
                    Expr::Var(j) => Expr::Var(permutation[*j]),
                    Expr::Succ(x) => Expr::Succ(rename(x)),
                    Expr::Call(f, args) => Expr::Call(*f, args.iter().map(rename).collect()),
                };
                terms[i].renamed[p] = index[&arena.intern(other)?];
            }
        }
        // Every term occurs once at its own root. Propagate multiplicities
        // down the DAG, including repeated children.
        for i in (0..terms.len()).rev() {
            terms[i].uses += 1;
            let count = terms[i].uses;
            match arena.expr(terms[i].expr) {
                Expr::Succ(x) => terms[index[x]].uses += count,
                Expr::Call(_, args) => {
                    for x in args {
                        terms[index[x]].uses += count;
                    }
                }
                _ => {}
            }
        }
        Ok(Self {
            arena,
            vocabulary,
            terms,
        })
    }
}

pub fn points(m: u64) -> Vec<[u64; 3]> {
    (0..=m)
        .flat_map(|x| (0..=m).flat_map(move |y| (0..=m).map(move |z| [x, y, z])))
        .collect()
}

/// Each coordinate triple is evaluated once per term. Indexes into the
/// 0..2 cube are shared with the smaller screen and the larger validation.
pub struct Samples {
    pub values: Vec<Vec<Value>>,
    pub small: Vec<usize>,
    pub cube: Vec<[u64; 3]>,
}
impl Samples {
    pub fn new(lang: &Language, fuel: u64) -> Self {
        let cube = points(2);
        let small = cube
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.iter().all(|&v| v <= 1).then_some(i))
            .collect();
        let values = lang
            .terms
            .iter()
            .map(|t| {
                cube.iter()
                    .map(|p| lang.arena.eval_expr(t.expr, p, fuel))
                    .collect()
            })
            .collect();
        Self {
            values,
            small,
            cube,
        }
    }
}
