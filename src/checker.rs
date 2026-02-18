use std::collections::HashMap;

use crate::{
    ast::{AssignmentTarget, BinaryOp, Expr, Stmt, TypedExpr, UnaryOp},
    types::Type,
};

pub type TypeEnv = HashMap<String, Type>;

pub fn typecheck(program: &mut Vec<Stmt>) -> Result<(), String> {
    let mut env = TypeEnv::new();

    for s in program.iter() {
        if let Stmt::Function {
            name,
            params,
            ret_type,
            ..
        } = s
        {
            let param_t: Vec<Type> = params.iter().map(|(_, t)| t.clone()).collect();
            let fun_t: Type = Type::Function {
                params: param_t,
                ret: Box::new(ret_type.clone()),
            };
            env.insert(name.clone(), fun_t);
        };
    }

    for s in program.iter_mut() {
        typecheck_stmt(s, &mut env)?;
    }
    Ok(())
}

fn typecheck_stmt(stmt: &mut Stmt, env: &mut TypeEnv) -> Result<Type, String> {
    match stmt {
        Stmt::Function {
            name,
            params,
            ret_type,
            body,
        } => {
            let mut lenv = env.clone();
            for (n, t) in params.iter() {
                lenv.insert(n.clone(), t.clone());
            }

            let mut bt = Type::Unit;
            for bs in body.iter_mut() {
                bt = typecheck_stmt(bs, &mut lenv)?;
            }

            if *ret_type != Type::Unknown && bt != Type::Unit {
                ret_type
                    .unify(&bt)
                    .map_err(|e| format!("Funciton '{}' return type mismatch: {}", name, e))?;
            }

            Ok(Type::Unit)
        }

        Stmt::Return(expr) => {
            typecheck_expr(expr, env)?;
            Ok(expr.ty.clone())
        }

        Stmt::Expr(expr) => {
            typecheck_expr(expr, env)?;
            Ok(expr.ty.clone())
        }

        Stmt::Assignment {
            name,
            type_val,
            value,
        } => {
            typecheck_expr(value, env)?;

            let var_type = if let Some(ann) = type_val {
                ann.unify(&value.ty)?;
                ann.clone()
            } else {
                value.ty.clone()
            };

            env.insert(name.clone(), var_type.clone());
            Ok(var_type)
        }

        Stmt::Reassignment { target, value } => {
            typecheck_expr(value, env)?;

            let target_type = typecheck_lval(target, env)?;
            target_type
                .unify(&value.ty)
                .map_err(|e| format!("Type Error in Reassignment: {}", e))?;

            Ok(Type::Unit)
        }
    }
}

fn typecheck_lval(target: &mut AssignmentTarget, env: &mut TypeEnv) -> Result<Type, String> {
    match target {
        AssignmentTarget::Ident(s) => env
            .get(s)
            .cloned()
            .ok_or_else(|| format!("The Variable '{}' does not exist", s)),

        AssignmentTarget::ArrayAccess { name, indices } => {
            let mut cur = env
                .get(name)
                .cloned()
                .ok_or_else(|| format!("The Variable '{}' does not exist", name))?;

            for expr in indices {
                typecheck_expr(expr, env)?;
                Type::Int
                    .unify(&expr.ty)
                    .map_err(|_| format!("Array index must be an Int - got '{:?}'", expr.ty))?;

                match cur {
                    Type::Array(a) => {
                        cur = *a;
                    }
                    _ => return Err(format!("Cannot index into Type - {:?}", cur)),
                }
            }

            Ok(cur)
        }
    }
}

fn typecheck_expr(expr: &mut TypedExpr, env: &TypeEnv) -> Result<(), String> {
    match &mut expr.expr {
        Expr::Int(_) => expr.ty = Type::Int,
        Expr::Float(_) => expr.ty = Type::Float,
        Expr::Bool(_) => expr.ty = Type::Bool,
        Expr::Str(_) => expr.ty = Type::String,

        Expr::Var(v) => {
            if let Some(t) = env.get(v) {
                expr.ty = t.clone();
            } else {
                return Err(format!("The Variable '{:?}' does not exist", v));
            }
        }

        Expr::Array(a) => {
            if a.is_empty() {
                expr.ty = Type::Array(Box::new(Type::Unknown))
            } else {
                let mut el_t = Type::Unknown;
                for e in a.iter_mut() {
                    typecheck_expr(e, env)?;

                    if el_t == Type::Unknown {
                        el_t = e.ty.clone();
                    } else {
                        el_t.unify(&e.ty).map_err(|_| {
                            format!(
                                "Array elements must have the same type - Expected {:?} got {:?}",
                                el_t, e.ty
                            )
                        })?;
                    }
                }

                expr.ty = Type::Array(Box::new(el_t));
            }
        }

        Expr::Unary { op, expr: e } => {
            typecheck_expr(e, env)?;

            match op {
                UnaryOp::Neg => {
                    if e.ty != Type::Int && e.ty != Type::Float {
                        return Err(format!(
                            "Can only negate an integer family type, found '{:?}'",
                            e.ty
                        ));
                    }
                    expr.ty = Type::Int;
                }

                UnaryOp::Not => {
                    if e.ty != Type::Bool {
                        return Err(format!(
                            "Can only use NOT on Boolean variables, found '{:?}'",
                            e.ty
                        ));
                    }
                    expr.ty = Type::Bool;
                }
            }
        }

        Expr::Binary { op, lhs, rhs } => {
            typecheck_expr(lhs, env)?;
            typecheck_expr(rhs, env)?;

            match op {
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Div | BinaryOp::Mul | BinaryOp::Mod => {
                    if !matches!(lhs.ty, Type::Int | Type::Float)
                        || !matches!(rhs.ty, Type::Int | Type::Float)
                    {
                        return Err(format!(
                            "Arithmetic operation requires int operands, found - '{:?}' and '{:?}'",
                            lhs.ty, rhs.ty,
                        ));
                    }
                    expr.ty = Type::Int;
                }

                BinaryOp::Lt | BinaryOp::Gt | BinaryOp::Le | BinaryOp::Ge => {
                    if lhs.ty != Type::Bool || rhs.ty != Type::Bool {
                        return Err(format!(
                            "Comparison operation requires boolean operands, found - '{:?}' and '{:?}'",
                            lhs.ty, rhs.ty,
                        ));
                    }
                    expr.ty = Type::Bool;
                }

                BinaryOp::And | BinaryOp::Or => {
                    if lhs.ty != Type::Bool || rhs.ty != Type::Bool {
                        return Err(format!(
                            "Logical operation requires boolean operands, found - '{:?}' and '{:?}'",
                            lhs.ty, rhs.ty,
                        ));
                    }
                    expr.ty = Type::Bool;
                }

                BinaryOp::Eq | BinaryOp::Ne => {
                    lhs.ty.unify(&rhs.ty)?;
                    expr.ty = Type::Bool;
                }
            }
        }
        Expr::Call { name, args } => {
            let ft = env
                .get(name)
                .ok_or_else(|| format!("Undefined Function '{:?}'", name))?
                .clone();

            if let Type::Function { params, ret } = ft {
                if args.len() != params.len() {
                    return Err(format!(
                        "Function {} expects {} arguments, got {}",
                        name,
                        params.len(),
                        args.len(),
                    ));
                }

                for (arg, pt) in args.iter_mut().zip(params.iter()) {
                    typecheck_expr(arg, env)?;
                    arg.ty.unify(pt)?;
                }

                expr.ty = *ret;
            } else {
                return Err(format!("{} is not a function", name));
            }
        }

        Expr::If { cond, then, else_ } => {
            typecheck_expr(cond, env)?;

            typecheck_expr(then, env)?;
            let then_ty = then.ty.clone();

            if let Some(e) = else_ {
                typecheck_expr(e, env)?;
                let else_ty = e.ty.clone();

                if then_ty != else_ty {
                    return Err("Type mismatch in if branches".into());
                }

                expr.ty = then_ty.clone();
            } else {
                expr.ty = Type::Unit;
            }
        }

        Expr::While { cond, body } => {
            typecheck_expr(cond, env)?;
            if cond.ty != Type::Bool {
                return Err(format!("While condition must be bool, got {}", cond.ty));
            }

            let mut body_env = env.clone();
            for stmt in body.iter_mut() {
                typecheck_stmt(stmt, &mut body_env)?;
            }

            expr.ty = Type::Unit;
        }

        Expr::For {
            var,
            start,
            end,
            body,
        } => {
            typecheck_expr(start, env)?;
            typecheck_expr(end, env)?;
            if start.ty != Type::Int || end.ty != Type::Int {
                return Err(format!(
                    "The For Loop must have integer ranges, got {} - {}",
                    start.ty, end.ty
                ));
            }

            let mut be = env.clone();
            be.insert(var.clone(), Type::Int);
            for s in body.iter_mut() {
                typecheck_stmt(s, &mut be)?;
            }

            expr.ty = Type::Unit;
        }

        Expr::ArrayAccess { name, indices } => {
            let mut arr_ty = env
                .get(name)
                .ok_or_else(|| format!("Undefined array '{}'", name))?
                .clone();

            for idx in indices.iter_mut() {
                typecheck_expr(idx, env)?;
                idx.ty.unify(&Type::Int)?;
                match arr_ty {
                    Type::Array(inner) => {
                        arr_ty = *inner;
                    }
                    _ => {
                        return Err(format!(
                            "'{}' is not indexable with {} indices",
                            name,
                            indices.len()
                        ));
                    }
                }
            }

            expr.ty = arr_ty;
        }

        Expr::Block { stmts, result } => {
            let mut block_env = env.clone();

            for stmt in stmts {
                typecheck_stmt(stmt, &mut block_env)?;
            }

            if let Some(e) = result {
                typecheck_expr(e, &mut block_env)?;
                expr.ty = e.ty.clone();
            } else {
                expr.ty = Type::Unit;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::*;
    use crate::types::Type;

    fn te(expr: Expr) -> TypedExpr {
        TypedExpr {
            expr,
            ty: Type::Unknown,
        }
    }

    #[test]
    fn test_literals() {
        let mut e = te(Expr::Int(5));
        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Int);

        let mut e = te(Expr::Float(3.14));
        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Float);

        let mut e = te(Expr::Bool(true));
        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Bool);

        let mut e = te(Expr::Str("hi".into()));
        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::String);
    }

    #[test]
    fn test_variable_lookup() {
        let mut env = TypeEnv::new();
        env.insert("x".into(), Type::Int);

        let mut e = te(Expr::Var("x".into()));
        typecheck_expr(&mut e, &env).unwrap();

        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_variable_missing() {
        let mut e = te(Expr::Var("x".into()));
        assert!(typecheck_expr(&mut e, &TypeEnv::new()).is_err());
    }

    #[test]
    fn test_array_uniform() {
        let mut e = te(Expr::Array(vec![te(Expr::Int(1)), te(Expr::Int(2))]));

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();

        assert_eq!(e.ty, Type::Array(Box::new(Type::Int)));
    }

    #[test]
    fn test_array_mismatch() {
        let mut e = te(Expr::Array(vec![te(Expr::Int(1)), te(Expr::Bool(true))]));

        assert!(typecheck_expr(&mut e, &TypeEnv::new()).is_err());
    }

    #[test]
    fn test_unary_neg_int() {
        let mut e = te(Expr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(te(Expr::Int(1))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_unary_not_bool() {
        let mut e = te(Expr::Unary {
            op: UnaryOp::Not,
            expr: Box::new(te(Expr::Bool(true))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Bool);
    }

    #[test]
    fn test_binary_add() {
        let mut e = te(Expr::Binary {
            op: BinaryOp::Add,
            lhs: Box::new(te(Expr::Int(1))),
            rhs: Box::new(te(Expr::Int(2))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_binary_logic() {
        let mut e = te(Expr::Binary {
            op: BinaryOp::And,
            lhs: Box::new(te(Expr::Bool(true))),
            rhs: Box::new(te(Expr::Bool(false))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Bool);
    }

    #[test]
    fn test_function_call() {
        let mut env = TypeEnv::new();

        env.insert(
            "add".into(),
            Type::Function {
                params: vec![Type::Int, Type::Int],
                ret: Box::new(Type::Int),
            },
        );

        let mut e = te(Expr::Call {
            name: "add".into(),
            args: vec![te(Expr::Int(1)), te(Expr::Int(2))],
        });

        typecheck_expr(&mut e, &env).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_function_call_wrong_args() {
        let mut env = TypeEnv::new();
        env.insert(
            "add".into(),
            Type::Function {
                params: vec![Type::Int],
                ret: Box::new(Type::Int),
            },
        );

        let mut e = te(Expr::Call {
            name: "add".into(),
            args: vec![te(Expr::Bool(true))],
        });

        assert!(typecheck_expr(&mut e, &env).is_err());
    }

    #[test]
    fn test_if_expr() {
        let mut e = te(Expr::If {
            cond: Box::new(te(Expr::Bool(true))),
            then: Box::new(te(Expr::Block {
                stmts: vec![],
                result: Some(Box::new(te(Expr::Int(1)))),
            })),
            else_: Some(Box::new(te(Expr::Block {
                stmts: vec![],
                result: Some(Box::new(te(Expr::Int(2)))),
            }))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_while_expr() {
        let mut e = te(Expr::While {
            cond: Box::new(te(Expr::Bool(true))),
            body: vec![],
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Unit);
    }

    #[test]
    fn test_for_expr() {
        let mut e = te(Expr::For {
            var: "i".into(),
            start: Box::new(te(Expr::Int(0))),
            end: Box::new(te(Expr::Int(5))),
            body: vec![],
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Unit);
    }

    #[test]
    fn test_array_access_valid() {
        let mut env = TypeEnv::new();
        env.insert("a".into(), Type::Array(Box::new(Type::Int)));

        let mut e = te(Expr::ArrayAccess {
            name: "a".into(),
            indices: vec![Box::new(te(Expr::Int(0)))],
        });

        typecheck_expr(&mut e, &env).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_array_access_invalid_index() {
        let mut env = TypeEnv::new();
        env.insert("a".into(), Type::Array(Box::new(Type::Int)));

        let mut e = te(Expr::ArrayAccess {
            name: "a".into(),
            indices: vec![Box::new(te(Expr::Bool(true)))],
        });

        assert!(typecheck_expr(&mut e, &env).is_err());
    }

    #[test]
    fn test_assignment() {
        let mut stmt = Stmt::Assignment {
            name: "x".into(),
            type_val: Some(Type::Int),
            value: te(Expr::Int(5)),
        };

        let mut env = TypeEnv::new();
        typecheck_stmt(&mut stmt, &mut env).unwrap();

        assert_eq!(env.get("x"), Some(&Type::Int));
    }

    #[test]
    fn test_reassignment() {
        let mut env = TypeEnv::new();
        env.insert("x".into(), Type::Int);

        let mut stmt = Stmt::Reassignment {
            target: AssignmentTarget::Ident("x".into()),
            value: te(Expr::Int(10)),
        };

        typecheck_stmt(&mut stmt, &mut env).unwrap();
    }
    #[test]
    fn test_block_expr() {
        let mut e = te(Expr::Block {
            stmts: vec![Stmt::Expr(te(Expr::Int(1))), Stmt::Expr(te(Expr::Int(2)))],
            result: Some(Box::new(te(Expr::Int(2)))),
        });

        typecheck_expr(&mut e, &TypeEnv::new()).unwrap();
        assert_eq!(e.ty, Type::Int);
    }

    #[test]
    fn test_full_program() {
        let mut program = vec![Stmt::Function {
            name: "main".into(),
            params: vec![],
            ret_type: Type::Int,
            body: vec![Stmt::Return(te(Expr::Int(5)))],
        }];

        assert!(typecheck(&mut program).is_ok());
    }
}
