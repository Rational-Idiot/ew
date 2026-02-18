use core::fmt;

#[derive(Debug, PartialEq, PartialOrd, Eq, Clone)]
pub enum Type {
    Unknown,
    Int,
    Float,
    Bool,
    String,
    Unit,
    Function { params: Vec<Type>, ret: Box<Type> },
    Array(Box<Type>),
}

impl Type {
    pub fn unify(&self, ot: &Type) -> Result<Type, String> {
        match (self, ot) {
            (Type::Int, Type::Int) => Ok(Type::Int),
            (Type::Bool, Type::Bool) => Ok(Type::Bool),
            (Type::Unit, Type::Unit) => Ok(Type::Unit),
            (Type::Float, Type::Float) => Ok(Type::Float),

            (Type::Unknown, t) | (t, Type::Unknown) => Ok(t.clone()),

            (
                Type::Function {
                    params: p1,
                    ret: r1,
                },
                Type::Function {
                    params: p2,
                    ret: r2,
                },
            ) => {
                let params: Result<Vec<_>, _> =
                    p1.iter().zip(p2.iter()).map(|(x, y)| x.unify(y)).collect();
                let ret = r1.unify(r2)?;

                Ok(Type::Function {
                    params: params?,
                    ret: Box::new(ret),
                })
            }
            _ => Err(format!(
                "Mismatched types - Expected {:?} found {:?}",
                self, ot
            )),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::Bool => write!(f, "bool"),
            Type::Unit => write!(f, "()"),
            Type::String => write!(f, "string"),
            Type::Unknown => write!(f, "?"),
            Type::Function { params, ret } => {
                let params_str: Vec<_> = params.iter().map(|t| t.to_string()).collect();
                write!(f, "({}) -> {}", params_str.join(", "), ret)
            }
            Type::Float => write!(f, "float"),
            Type::Array(t) => write!(f, "Array[{}]", *t),
        }
    }
}
