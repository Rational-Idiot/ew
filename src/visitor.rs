use crate::{
    ast::{BinaryOp, Expr, Stmt, TypedExpr, UnaryOp},
    types::Type,
};

pub trait Visitor {
    fn visit_stmt(&mut self, s: &Stmt) -> Stmt {
        match s {
            Stmt::Function {
                name,
                params,
                ret_type,
                body,
            } => self.visit_function(name, params, ret_type, body),

            Stmt::Return(e) => Stmt::Return(self.visit_expr(e)),

            Stmt::Assignment {
                name,
                type_val,
                value,
            } => self.visit_assignment(name, type_val, value),

            Stmt::Reassignment { target, value } => Stmt::Reassignment {
                target: target.clone(),
                value: self.visit_expr(value),
            },

            Stmt::Expr(e) => Stmt::Expr(self.visit_expr(e)),
        }
    }

    fn visit_expr(&mut self, expr: &TypedExpr) -> TypedExpr {
        let e = match &expr.expr {
            Expr::Str(s) => self.visit_str(s),
            Expr::Int(i) => self.visit_int(*i),
            Expr::Float(f) => self.visit_float(*f),
            Expr::Bool(b) => self.visit_bool(*b),
            Expr::Array(v) => self.visit_array(v),
            Expr::ArrayAccess { name, indices } => self.visit_array_access(name, indices),
            Expr::For {
                var,
                start,
                end,
                body,
            } => self.visit_for(var, start.as_ref(), end.as_ref(), body),

            Expr::Var(s) => self.visit_var(s),
            Expr::Unary { op, expr } => self.visit_unary(op, expr.as_ref()),
            Expr::Binary { op, lhs, rhs } => self.visit_binary(op, lhs.as_ref(), rhs.as_ref()),
            Expr::Call { name, args } => self.visit_call(name, args),
            Expr::While { cond, body } => self.visit_while(cond.as_ref(), body),
            Expr::Block { stmts, result } => self.visit_block(stmts, result.as_deref()),
            Expr::If { cond, then, else_ } => {
                self.visit_if(cond.as_ref(), then.as_ref(), else_.as_deref())
            }
        };

        TypedExpr {
            expr: e,
            ty: expr.ty.clone(),
        }
    }

    fn visit_str(&mut self, s: &str) -> Expr {
        Expr::Str(s.into())
    }

    fn visit_int(&mut self, i: i64) -> Expr {
        Expr::Int(i)
    }

    fn visit_float(&mut self, i: f64) -> Expr {
        Expr::Float(i)
    }

    fn visit_bool(&mut self, b: bool) -> Expr {
        Expr::Bool(b)
    }

    fn visit_var(&mut self, name: &str) -> Expr {
        Expr::Var(name.to_string())
    }

    fn visit_array(&mut self, a: &[TypedExpr]) -> Expr {
        let va = a.iter().map(|e| self.visit_expr(e)).collect();
        Expr::Array(va)
    }

    fn visit_for(&mut self, var: &str, start: &TypedExpr, end: &TypedExpr, body: &[Stmt]) -> Expr {
        let v_var = var.to_string();
        let v_start = self.visit_expr(start);
        let v_end = self.visit_expr(end);
        let v_body = body.iter().map(|s| self.visit_stmt(s)).collect();

        Expr::For {
            var: v_var,
            start: Box::new(v_start),
            end: Box::new(v_end),
            body: v_body,
        }
    }

    fn visit_array_access(&mut self, name: &str, indices: &[Box<TypedExpr>]) -> Expr {
        let id = indices
            .iter()
            .map(|e| Box::new(self.visit_expr(e.as_ref())))
            .collect();

        Expr::ArrayAccess {
            name: name.to_string(),
            indices: id,
        }
    }

    fn visit_unary(&mut self, op: &UnaryOp, expr: &TypedExpr) -> Expr {
        let v_expr = self.visit_expr(expr);

        Expr::Unary {
            op: op.clone(),
            expr: Box::new(v_expr),
        }
    }

    fn visit_binary(&mut self, op: &BinaryOp, lhs: &TypedExpr, rhs: &TypedExpr) -> Expr {
        let v_lhs = self.visit_expr(lhs);
        let v_rhs = self.visit_expr(rhs);

        Expr::Binary {
            op: op.clone(),
            lhs: Box::new(v_lhs),
            rhs: Box::new(v_rhs),
        }
    }

    fn visit_call(&mut self, name: &str, args: &[TypedExpr]) -> Expr {
        let v_args = args.iter().map(|a| self.visit_expr(a)).collect();

        Expr::Call {
            name: name.to_string(),
            args: v_args,
        }
    }

    fn visit_while(&mut self, cond: &TypedExpr, body: &[Stmt]) -> Expr {
        let v_cond = self.visit_expr(cond);
        let v_body = body.iter().map(|s| self.visit_stmt(s)).collect();

        Expr::While {
            cond: Box::new(v_cond),
            body: v_body,
        }
    }

    fn visit_block(&mut self, stmts: &[Stmt], result: Option<&TypedExpr>) -> Expr {
        let v_stmts = stmts.iter().map(|s| self.visit_stmt(s)).collect();

        let v_result = result.map(|e| Box::new(self.visit_expr(e)));

        Expr::Block {
            stmts: v_stmts,
            result: v_result,
        }
    }

    fn visit_if(&mut self, cond: &TypedExpr, then: &TypedExpr, else_: Option<&TypedExpr>) -> Expr {
        let v_cond = self.visit_expr(cond);
        let v_then = self.visit_expr(then);
        let v_else = else_.map(|e| Box::new(self.visit_expr(e)));

        Expr::If {
            cond: Box::new(v_cond),
            then: Box::new(v_then),
            else_: v_else,
        }
    }

    fn visit_function(
        &mut self,
        name: &str,
        params: &[(String, Type)],
        ret_type: &Type,
        body: &[Stmt],
    ) -> Stmt {
        let v_body = body.iter().map(|s| self.visit_stmt(s)).collect();

        Stmt::Function {
            name: name.to_string(),
            params: params.to_vec(),
            ret_type: ret_type.clone(),
            body: v_body,
        }
    }

    fn visit_assignment(&mut self, name: &str, type_val: &Option<Type>, value: &TypedExpr) -> Stmt {
        Stmt::Assignment {
            name: name.to_string(),
            type_val: type_val.clone(),
            value: self.visit_expr(value),
        }
    }
}

pub struct ConstFolder;

impl ConstFolder {
    pub fn new() -> Self {
        ConstFolder
    }

    pub fn fold_prog(stmts: &[Stmt]) -> Vec<Stmt> {
        let mut folder = ConstFolder::new();
        stmts.iter().map(|s| folder.visit_stmt(s)).collect()
    }
}

impl Default for ConstFolder {
    fn default() -> Self {
        Self::new()
    }
}

impl Visitor for ConstFolder {
    fn visit_binary(&mut self, op: &BinaryOp, lhs: &TypedExpr, rhs: &TypedExpr) -> Expr {
        let l = self.visit_expr(lhs);
        let r = self.visit_expr(rhs);

        if let (Expr::Int(lv), Expr::Int(rv)) = (&l.expr, &r.expr) {
            let res = match op {
                BinaryOp::Add => Some(lv + rv),
                BinaryOp::Sub => Some(lv - rv),
                BinaryOp::Div => Some(lv / rv),
                BinaryOp::Mul => Some(lv * rv),
                _ => None,
            };
            if let Some(val) = res {
                return Expr::Int(val);
            }
        }

        if let (Expr::Int(lv), Expr::Int(rv)) = (&l.expr, &r.expr) {
            let res = match op {
                BinaryOp::Lt => Some(*lv < *rv),
                BinaryOp::Gt => Some(*lv > *rv),
                BinaryOp::Le => Some(*lv <= *rv),
                BinaryOp::Ge => Some(*lv >= *rv),
                BinaryOp::Eq => Some(*lv == *rv),
                BinaryOp::Ne => Some(*lv != *rv),
                _ => None,
            };
            if let Some(val) = res {
                return Expr::Bool(val);
            }
        }

        Expr::Binary {
            op: *op,
            lhs: Box::new(l),
            rhs: Box::new(r),
        }
    }

    fn visit_unary(&mut self, op: &UnaryOp, expr: &TypedExpr) -> Expr {
        let e = self.visit_expr(expr);

        match (&op, &e.expr) {
            (UnaryOp::Neg, Expr::Int(n)) => Expr::Int(-n),
            (UnaryOp::Not, Expr::Bool(b)) => Expr::Bool(!b),
            _ => Expr::Unary {
                op: op.clone(),
                expr: Box::new(e),
            },
        }
    }
}

pub struct AlgebraicSimplifier;

impl AlgebraicSimplifier {
    pub fn new() -> Self {
        AlgebraicSimplifier
    }

    pub fn simplify_prog(stmt: &[Stmt]) -> Vec<Stmt> {
        let mut simpl = AlgebraicSimplifier::new();
        stmt.iter().map(|s| simpl.visit_stmt(s)).collect()
    }
}

impl Default for AlgebraicSimplifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Visitor for AlgebraicSimplifier {
    fn visit_binary(&mut self, op: &BinaryOp, lhs: &TypedExpr, rhs: &TypedExpr) -> Expr {
        let l = self.visit_expr(lhs);
        let r = self.visit_expr(rhs);

        match (&op, &l.expr, &r.expr) {
            (BinaryOp::Add, _, Expr::Int(0)) => return l.expr,
            (BinaryOp::Add, Expr::Int(0), _) => return r.expr,
            (BinaryOp::Sub, _, Expr::Int(0)) => return l.expr,
            (BinaryOp::Mul, _, Expr::Int(0)) => return Expr::Int(0),
            (BinaryOp::Mul, Expr::Int(0), _) => return Expr::Int(0),
            (BinaryOp::Mul, _, Expr::Int(1)) => return l.expr,
            (BinaryOp::Mul, Expr::Int(1), _) => return r.expr,
            (BinaryOp::Div, _, Expr::Int(1)) => return l.expr,
            (BinaryOp::Div, Expr::Int(0), _) if r.expr != Expr::Int(0) => return Expr::Int(0),
            _ => {}
        }
        Expr::Binary {
            op: *op,
            lhs: Box::new(l),
            rhs: Box::new(r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{BinaryOp, Expr, Stmt, TypedExpr, UnaryOp};
    use crate::types::Type;

    fn int(n: i64) -> TypedExpr {
        TypedExpr {
            expr: Expr::Int(n),
            ty: Type::Int,
        }
    }

    fn bool_(b: bool) -> TypedExpr {
        TypedExpr {
            expr: Expr::Bool(b),
            ty: Type::Bool,
        }
    }

    fn bin(op: BinaryOp, l: TypedExpr, r: TypedExpr) -> TypedExpr {
        TypedExpr {
            expr: Expr::Binary {
                op,
                lhs: Box::new(l),
                rhs: Box::new(r),
            },
            ty: Type::Int,
        }
    }

    fn unary(op: UnaryOp, e: TypedExpr) -> TypedExpr {
        TypedExpr {
            expr: Expr::Unary {
                op,
                expr: Box::new(e),
            },
            ty: Type::Int,
        }
    }

    #[test]
    fn const_add() {
        let expr = bin(BinaryOp::Add, int(2), int(3));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(5));
    }

    #[test]
    fn const_sub() {
        let expr = bin(BinaryOp::Sub, int(7), int(4));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(3));
    }

    #[test]
    fn const_mul() {
        let expr = bin(BinaryOp::Mul, int(6), int(5));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);

        assert_eq!(out.expr, Expr::Int(30));
    }

    #[test]
    fn const_div() {
        let expr = bin(BinaryOp::Div, int(20), int(4));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);

        assert_eq!(out.expr, Expr::Int(5));
    }

    #[test]
    fn const_lt() {
        let expr = bin(BinaryOp::Lt, int(2), int(3));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Bool(true));
    }

    #[test]
    fn const_eq() {
        let expr = bin(BinaryOp::Eq, int(5), int(5));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Bool(true));
    }

    #[test]
    fn unary_neg() {
        let expr = unary(UnaryOp::Neg, int(5));
        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(-5));
    }

    #[test]
    fn unary_not() {
        let expr = TypedExpr {
            expr: Expr::Unary {
                op: UnaryOp::Not,
                expr: Box::new(bool_(true)),
            },
            ty: Type::Bool,
        };

        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Bool(false));
    }

    #[test]
    fn add_zero_rhs() {
        let expr = bin(BinaryOp::Add, int(5), int(0));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(5));
    }

    #[test]
    fn add_zero_lhs() {
        let expr = bin(BinaryOp::Add, int(0), int(9));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(9));
    }

    #[test]
    fn mul_by_zero() {
        let expr = bin(BinaryOp::Mul, int(7), int(0));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(0));
    }

    #[test]
    fn mul_by_one() {
        let expr = bin(BinaryOp::Mul, int(7), int(1));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(7));
    }

    #[test]
    fn div_by_one() {
        let expr = bin(BinaryOp::Div, int(42), int(1));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(42));
    }

    #[test]
    fn zero_div_x() {
        let expr = bin(BinaryOp::Div, int(0), int(5));
        let mut s = AlgebraicSimplifier::new();
        let out = s.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(0));
    }

    #[test]
    fn nested_const_fold() {
        // (2 + 3) * 4 → 20
        let expr = TypedExpr {
            expr: Expr::Binary {
                op: BinaryOp::Mul,
                lhs: Box::new(bin(BinaryOp::Add, int(2), int(3))),
                rhs: Box::new(int(4)),
            },
            ty: Type::Int,
        };

        let mut f = ConstFolder::new();
        let out = f.visit_expr(&expr);
        assert_eq!(out.expr, Expr::Int(20));
    }

    #[test]
    fn assignment_is_folded() {
        let stmt = Stmt::Assignment {
            name: "x".into(),
            type_val: Some(Type::Int),
            value: bin(BinaryOp::Add, int(2), int(3)),
        };

        let mut f = ConstFolder::new();
        let out = f.visit_stmt(&stmt);

        match out {
            Stmt::Assignment { value, .. } => {
                assert_eq!(value.expr, Expr::Int(5));
            }
            _ => panic!("expected assignment"),
        }
    }

    #[test]
    fn return_is_folded() {
        let stmt = Stmt::Return(bin(BinaryOp::Add, int(1), int(2)));

        let mut f = ConstFolder::new();
        let out = f.visit_stmt(&stmt);

        match out {
            Stmt::Return(e) => assert_eq!(e.expr, Expr::Int(3)),
            _ => panic!("expected return"),
        }
    }
}
