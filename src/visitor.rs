use crate::ast::{Expr, Stmt, TypedExpr};

pub trait Visitor {
    fn visit_stmt(&mut self, s: &Stmt) -> Stmt {
        match s {
            Stmt::Function {
                name,
                params,
                ret_type,
                body,
            } => {
                let v_body = body.iter().map(|stmt| self.visit_stmt(stmt)).collect();
                Stmt::Function {
                    name: name.clone(),
                    params: params.clone(),
                    ret_type: ret_type.clone(),
                    body: v_body,
                }
            }

            Stmt::Return(e) => Stmt::Return(self.visit_expr(e)),

            Stmt::Assignment {
                name,
                type_val,
                value,
            } => Stmt::Assignment {
                name: name.clone(),
                type_val: type_val.clone(),
                value: self.visit_expr(value),
            },

            Stmt::Reassignment { target, value } => Stmt::Reassignment {
                target: target.clone(),
                value: self.visit_expr(value),
            },

            Stmt::Expr(e) => Stmt::Expr(self.visit_expr(e)),
        }
    }

    fn visit_expr(&mut self, expr: &TypedExpr) -> TypedExpr {
        let e = match &expr.expr {
            Expr::Str(s) => self.visit_str(*s),
            Expr::Int(i) => self.visit_int(*i),
            Expr::Var(s) => self.visit_var(s),
            Expr::Float(f) => self.visit_float(*f),
            Expr::Bool(b) => self.visit_bool(*b),
            Expr::Array(v) => {
                let va = v.iter().map(|e| self.visit_expr(e)).collect();
                Expr::Array(va)
            }
            Expr::ArrayAccess { name, indices } => {
                let id = indices
                    .iter()
                    .map(|e| Box::new(self.visit_expr(&**e)))
                    .collect();
                Expr::ArrayAccess {
                    name: name.clone(),
                    indices: id,
                }
            }

            Expr::For {
                var,
                start,
                end,
                body,
            } => {
                let v_var = *var;
                let v_start = self.visit_expr(&**start);
                let v_end = self.visit_expr(&**end);
                let v_body = body.iter().map(|s| self.visit_stmt(s)).collect();

                Expr::For {
                    var: v_var,
                    start: Box::new(v_start),
                    end: Box::new(v_end),
                    body: v_body,
                }
            }
        };

        TypedExpr {
            expr: e,
            ty: expr.ty.clone(),
        }
    }

    fn visit_str(&mut self, s: String) -> Expr {
        Expr::Str(s)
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
}
