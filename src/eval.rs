use crate::{Arena, Definition, Expr, ExprId, FuncId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalError {
    Overflow,
    FuelExhausted,
}

struct Evaluator<'a> {
    arena: &'a Arena,
    fuel: u64,
}

impl Arena {
    /// Evaluate a valid definition with exactly one input per argument.
    pub fn eval(&self, id: FuncId, inputs: &[u64], fuel: u64) -> Result<u64, EvalError> {
        Evaluator { arena: self, fuel }.function(id, inputs)
    }

    /// Evaluate an expression in a supplied scope, for instance a recursion step.
    pub fn eval_expr(&self, id: ExprId, scope: &[u64], fuel: u64) -> Result<u64, EvalError> {
        Evaluator { arena: self, fuel }.expression(id, scope)
    }
}

impl Evaluator<'_> {
    fn charge(&mut self) -> Result<(), EvalError> {
        self.fuel = self.fuel.checked_sub(1).ok_or(EvalError::FuelExhausted)?;
        Ok(())
    }

    fn function(&mut self, id: FuncId, inputs: &[u64]) -> Result<u64, EvalError> {
        let def = self.arena.definition(id);
        assert_eq!(def.arity(), inputs.len(), "wrong argument count");
        self.charge()?;
        match def {
            Definition::Direct { body, .. } => self.expression(body, inputs),
            Definition::Recursive { base, step, arity } => {
                let (&count, prefix) = inputs.split_last().unwrap();
                let mut result = self.expression(base, prefix)?;
                let mut scope = Vec::with_capacity(arity + 1);
                scope.extend_from_slice(prefix);
                scope.extend([0, 0]);
                for i in 0..count {
                    self.charge()?;
                    scope[arity - 1] = i;
                    scope[arity] = result;
                    result = self.expression(step, &scope)?;
                }
                Ok(result)
            }
        }
    }

    fn expression(&mut self, id: ExprId, scope: &[u64]) -> Result<u64, EvalError> {
        self.charge()?;
        match self.arena.expr(id) {
            Expr::Zero => Ok(0),
            Expr::Var(j) => Ok(scope[*j]),
            Expr::Succ(child) => self
                .expression(*child, scope)?
                .checked_add(1)
                .ok_or(EvalError::Overflow),
            Expr::Call(f, args) => {
                let mut values = Vec::with_capacity(args.len());
                for &arg in args {
                    values.push(self.expression(arg, scope)?);
                }
                self.function(*f, &values)
            }
        }
    }
}
