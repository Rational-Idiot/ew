// use crate::{interpreter::Val, types::Type};

use core::fmt;

use crate::types::Type;

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Function {
        name: String,
        params: Vec<(String, Type)>,
        ret_type: Type,
        body: Vec<Stmt>,
    },

    Return(TypedExpr),
    Assignment {
        name: String,
        type_val: Option<Type>,
        value: TypedExpr,
    },
    Reassignment {
        target: AssignmentTarget,
        value: TypedExpr,
    },
    Expr(TypedExpr),
}

#[derive(Debug, PartialEq, Clone)]
pub enum AssignmentTarget {
    Ident(String),
    ArrayAccess {
        name: String,
        indices: Vec<Box<TypedExpr>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Array(Vec<TypedExpr>),
    ArrayAccess {
        name: String,
        indices: Vec<Box<TypedExpr>>,
    },
    Var(String),

    Unary {
        op: UnaryOp,
        expr: Box<TypedExpr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<TypedExpr>,
        rhs: Box<TypedExpr>,
    },
    Call {
        name: String,
        args: Vec<TypedExpr>,
    },
    If {
        cond: Box<TypedExpr>,
        then: Box<TypedExpr>,
        else_: Option<Box<TypedExpr>>,
    },
    While {
        cond: Box<TypedExpr>,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        start: Box<TypedExpr>,
        end: Box<TypedExpr>,
        body: Vec<Stmt>,
    },

    Block {
        stmts: Vec<Stmt>,
        result: Option<Box<TypedExpr>>,
    },
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Int(n) => write!(f, "{}", n),
            Expr::Bool(b) => write!(f, "{}", b),
            Expr::Var(name) => write!(f, "{}", name),
            Expr::Float(fl) => write!(f, "{}", fl),
            Expr::Str(s) => write!(f, "{}", s),
            Expr::Unary { op, expr } => write!(f, "({}{})", op, expr.expr),
            Expr::Binary { op, lhs, rhs } => {
                write!(f, "({} {} {})", lhs.expr, op, rhs.expr)
            }
            Expr::Call { name, args } => {
                let args_str: Vec<_> = args.iter().map(|a| a.expr.to_string()).collect();
                write!(f, "{}({})", name, args_str.join(", "))
            }
            Expr::If { cond, .. } => write!(f, "if ({}) {{ ... }} else {{ ... }}", cond.expr),
            Expr::While { cond, .. } => write!(f, "while ({}) {{ ... }}", cond.expr),
            Expr::For {
                var,
                start,
                end,
                body: _,
            } => {
                write!(f, "for {} in {}..{}  {{ ... }}", var, start, end)
            }
            Expr::Block { .. } => write!(f, "{{ ... }}"),
            Expr::Array(a) => {
                let inner = a
                    .iter()
                    .map(|e| format!("{}", e))
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "[{}]", inner)
            }
            Expr::ArrayAccess { name, indices } => {
                write!(f, "{}", name)?;
                for idx in indices {
                    write!(f, "[{}]", idx)?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnaryOp::Neg => write!(f, "-"),
            UnaryOp::Not => write!(f, "!"),
        }
    }
}
impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BinaryOp::Add => write!(f, "+"),
            BinaryOp::Sub => write!(f, "-"),
            BinaryOp::Mul => write!(f, "*"),
            BinaryOp::Div => write!(f, "/"),
            BinaryOp::Mod => write!(f, "%"),
            BinaryOp::Lt => write!(f, "<"),
            BinaryOp::Gt => write!(f, ">"),
            BinaryOp::Le => write!(f, "<="),
            BinaryOp::Ge => write!(f, ">="),
            BinaryOp::Eq => write!(f, "=="),
            BinaryOp::Ne => write!(f, "!="),
            BinaryOp::And => write!(f, "&&"),
            BinaryOp::Or => write!(f, "||"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,

    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,

    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypedExpr {
    pub expr: Expr,
    pub ty: Type,
}

impl TypedExpr {
    pub fn new(expr: Expr, ty: Type) -> TypedExpr {
        TypedExpr { expr, ty }
    }

    pub fn unknown(expr: Expr) -> TypedExpr {
        TypedExpr {
            expr,
            ty: Type::Unknown,
        }
    }
}

impl fmt::Display for TypedExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.expr, self.ty)
    }
}
