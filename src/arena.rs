use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExprId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FuncId(pub(crate) usize);

impl FuncId {
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Expr {
    Zero,
    Var(usize),
    Succ(ExprId),
    Call(FuncId, Box<[ExprId]>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Definition {
    Direct {
        arity: usize,
        body: ExprId,
    },
    Recursive {
        arity: usize,
        base: ExprId,
        step: ExprId,
    },
}

impl Definition {
    pub fn arity(self) -> usize {
        match self {
            Self::Direct { arity, .. } | Self::Recursive { arity, .. } => arity,
        }
    }
}

struct Node {
    expr: Expr,
    width: usize,
    cost: usize,
}

/// IDs refer to immutable nodes in the arena that issued them.
pub struct Arena {
    nodes: Vec<Node>,
    functions: Vec<(Definition, usize)>,
    expressions: HashMap<Expr, ExprId>,
    definitions: HashMap<Definition, FuncId>,
    limit: usize,
    references: Vec<FuncId>,
}

impl Arena {
    pub fn new(limit: usize) -> Self {
        Self {
            nodes: Vec::new(),
            functions: Vec::new(),
            expressions: HashMap::new(),
            definitions: HashMap::new(),
            limit,
            references: Vec::new(),
        }
    }

    pub fn ids(&self) -> impl ExactSizeIterator<Item = FuncId> {
        (0..self.functions.len()).map(FuncId)
    }
    pub fn expr(&self, id: ExprId) -> &Expr {
        &self.nodes[id.0].expr
    }
    pub fn definition(&self, id: FuncId) -> Definition {
        self.functions[id.0].0
    }
    pub fn cost(&self, id: FuncId) -> usize {
        self.functions[id.0].1
    }

    // Existing call costs must never change underneath the cached nodes.
    pub(crate) fn discount(&mut self, id: FuncId) -> Result<(), &'static str> {
        if id.0 >= self.functions.len() {
            return Err("reference outside the current archive");
        }
        if self.references.contains(&id)
            || self
                .nodes
                .iter()
                .any(|node| matches!(node.expr, Expr::Call(f, _) if f == id))
        {
            return Err("only previously uncalled functions can be discounted");
        }
        self.references.push(id);
        Ok(())
    }

    pub(crate) fn reference_cost(&self, id: FuncId) -> usize {
        if self.references.contains(&id) {
            1
        } else {
            self.cost(id)
        }
    }
    fn node(&self, id: ExprId) -> Result<&Node, &'static str> {
        self.nodes.get(id.0).ok_or("unknown expression")
    }
    fn check_limit(&self) -> Result<(), &'static str> {
        if self
            .nodes
            .len()
            .checked_add(self.functions.len())
            .ok_or("size overflow")?
            >= self.limit
        {
            return Err("node limit reached");
        }
        Ok(())
    }

    pub fn intern(&mut self, expr: Expr) -> Result<ExprId, &'static str> {
        if let Some(&id) = self.expressions.get(&expr) {
            return Ok(id);
        }
        self.check_limit()?;
        let (width, cost) = match &expr {
            Expr::Zero => (0, 1),
            Expr::Var(j) => (j.checked_add(1).ok_or("scope overflow")?, 1),
            Expr::Succ(child) => {
                let node = self.node(*child)?;
                (node.width, node.cost.checked_add(1).ok_or("cost overflow")?)
            }
            Expr::Call(id, args) => {
                let &(def, _) = self.functions.get(id.0).ok_or("unknown callee")?;
                if def.arity() != args.len() {
                    return Err("wrong argument count");
                }
                let mut width = 0;
                let mut cost = self
                    .reference_cost(*id)
                    .checked_add(1)
                    .ok_or("cost overflow")?;
                for &arg in args {
                    let node = self.node(arg)?;
                    width = width.max(node.width);
                    cost = cost.checked_add(node.cost).ok_or("cost overflow")?;
                }
                (width, cost)
            }
        };
        let id = ExprId(self.nodes.len());
        self.nodes.push(Node {
            expr: expr.clone(),
            width,
            cost,
        });
        self.expressions.insert(expr, id);
        Ok(id)
    }

    pub fn define(&mut self, def: Definition) -> Result<FuncId, &'static str> {
        if let Some(&id) = self.definitions.get(&def) {
            return Ok(id);
        }
        self.check_limit()?;
        let n = def.arity();
        if n == 0 {
            return Err("zero arity");
        }
        let scoped = |id, width| {
            let node = self.node(id)?;
            if node.width > width {
                return Err("variable out of scope");
            }
            Ok(node.cost)
        };
        let inner = match def {
            Definition::Direct { body, .. } => scoped(body, n)?,
            Definition::Recursive { base, step, .. } => {
                let b = scoped(base, n - 1)?;
                let s = scoped(step, n.checked_add(1).ok_or("scope overflow")?)?;
                b.checked_add(s).ok_or("cost overflow")?
            }
        };
        let id = FuncId(self.functions.len());
        self.functions
            .push((def, inner.checked_add(1).ok_or("cost overflow")?));
        self.definitions.insert(def, id);
        Ok(id)
    }

    pub fn expression_text(&self, id: ExprId) -> String {
        match self.expr(id) {
            Expr::Zero => "0".into(),
            Expr::Var(j) => format!("${j}"),
            Expr::Succ(child) => format!("(s {})", self.expression_text(*child)),
            Expr::Call(id, args) => {
                let mut text = format!("(f{}", id.0);
                for &arg in args {
                    text.push(' ');
                    text.push_str(&self.expression_text(arg));
                }
                text.push(')');
                text
            }
        }
    }

    pub fn render(&self, id: FuncId) -> String {
        match self.definition(id) {
            Definition::Direct { arity, body } => {
                format!("(def {arity} {})", self.expression_text(body))
            }
            Definition::Recursive { arity, base, step } => format!(
                "(rec {arity} {} {})",
                self.expression_text(base),
                self.expression_text(step)
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scopes_and_ids() {
        let mut a = Arena::new(7);
        let x = a.intern(Expr::Var(0)).unwrap();
        assert_eq!(a.intern(Expr::Var(0)), Ok(x));
        let id = Definition::Direct { arity: 1, body: x };
        let f = a.define(id).unwrap();
        assert_eq!(a.define(id), Ok(f));
        assert!(a.define(Definition::Direct { arity: 2, body: x }).is_ok());
        let zero = a.intern(Expr::Zero).unwrap();
        assert!(a
            .define(Definition::Direct {
                arity: 0,
                body: zero
            })
            .is_err());
        assert!(a
            .define(Definition::Recursive {
                arity: 1,
                base: x,
                step: x
            })
            .is_err());
        let bad = a.intern(Expr::Var(2)).unwrap();
        assert!(a
            .define(Definition::Recursive {
                arity: 1,
                base: zero,
                step: bad
            })
            .is_err());
        assert!(a.intern(Expr::Call(FuncId(10), Box::new([zero]))).is_err());
        assert!(a.intern(Expr::Call(f, Box::new([]))).is_err());
        assert!(a.intern(Expr::Succ(ExprId(30))).is_err());
        let closed = a.intern(Expr::Call(f, Box::new([zero]))).unwrap();
        let r = a
            .define(Definition::Recursive {
                arity: 1,
                base: closed,
                step: x,
            })
            .unwrap();
        assert_eq!(a.render(r), "(rec 1 (f0 0) $0)");
        assert_eq!(a.cost(r), 6);
        assert!(a.intern(Expr::Succ(x)).is_err());
        assert_eq!(a.define(id), Ok(f));
    }
}
