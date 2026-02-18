#![allow(unused)]
use std::fmt::format;

use pest::{Parser, iterators::Pair};

use crate::{
    ast::{AssignmentTarget, BinaryOp, Expr, Stmt, TypedExpr, UnaryOp},
    types::Type,
};

#[derive(pest_derive::Parser)]
#[grammar = "./grammar.pest"]
struct LangParser;

pub fn parse(source: &str) -> Result<Vec<Stmt>, String> {
    let pairs =
        LangParser::parse(Rule::Program, source).map_err(|e| format!("Parsing error {}", e))?;

    let mut program = Vec::new();
    for pair in pairs {
        match pair.as_rule() {
            Rule::Stmt => program.push(parse_stmt(pair)?),
            Rule::EOI => {}
            _ => {}
        }
    }
    Ok(program)
}

fn parse_stmt(pair: Pair<Rule>) -> Result<Stmt, String> {
    let inner = pair.into_inner().next().unwrap();
    match inner.as_rule() {
        Rule::Function => parse_func(inner),
        Rule::Return => parse_ret(inner),
        Rule::Assignment => parse_ass(inner),
        Rule::Reassignment => parse_reass(inner),
        Rule::Expr | Rule::ValueExpr | Rule::ControlExpr => Ok(Stmt::Expr(parse_expr(inner)?)),
        r => Err(format!("Unexpected statement rule: {:#?}", r)),
    }
}

fn parse_expr(pair: Pair<Rule>) -> Result<TypedExpr, String> {
    let expr = match pair.as_rule() {
        Rule::Expr | Rule::ValueExpr | Rule::ControlExpr | Rule::TrailingExpr => {
            let inner = pair.into_inner().next().unwrap();
            parse_expr(inner)?.expr
        }
        Rule::Conditional => parse_conditional(pair)?,
        Rule::Comp => parse_binary(pair)?,
        Rule::Unary => return parse_unary(pair),
        Rule::WhileLoop => parse_while(pair)?,
        Rule::ForLoop => parse_for(pair)?,
        Rule::Range => parse_for(pair)?,
        Rule::Additive => parse_binary(pair)?,
        Rule::Multiplicative => parse_binary(pair)?,
        Rule::Call => return parse_call(pair),
        Rule::Literal => parse_literal(pair)?,
        Rule::Ident => Expr::Var(pair.as_str().to_string()),
        Rule::ArrayAccess => parse_access(pair)?,
        Rule::Block => {
            let (stmts, res) = parse_block(pair)?;
            Expr::Block {
                stmts,
                result: res.map(Box::new),
            }
        }
        r => return Err(format!("Unexpected expression rule: {:#?}", r)),
    };
    Ok(TypedExpr::unknown(expr))
}

fn parse_conditional(pair: Pair<Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();

    let cond = Box::new(parse_expr(inner.next().unwrap())?);

    let (then_stmts, then_expr) = parse_block(inner.next().unwrap())?;
    let then_block = TypedExpr::unknown(Expr::Block {
        stmts: then_stmts,
        result: then_expr.map(Box::new),
    });

    let else_block = if let Some(else_branch) = inner.next() {
        let (else_stmts, else_expr) = parse_block(else_branch)?;
        Some(Box::new(TypedExpr::unknown(Expr::Block {
            stmts: else_stmts,
            result: else_expr.map(Box::new),
        })))
    } else {
        None
    };

    Ok(Expr::If {
        cond,
        then: Box::new(then_block),
        else_: else_block,
    })
}

fn parse_binary(pair: Pair<Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();
    let mut lhs = parse_expr(inner.next().unwrap())?;
    while let Some(op_pair) = inner.next() {
        let op = match op_pair.as_str() {
            "+" => BinaryOp::Add,
            "-" => BinaryOp::Sub,
            "*" => BinaryOp::Mul,
            "/" => BinaryOp::Div,
            "%" => BinaryOp::Mod,
            "==" => BinaryOp::Eq,
            "!=" => BinaryOp::Ne,
            "<" => BinaryOp::Lt,
            "<=" => BinaryOp::Le,
            ">=" => BinaryOp::Ge,
            ">" => BinaryOp::Gt,
            "&&" => BinaryOp::And,
            "||" => BinaryOp::Or,
            e => return Err(format!("Unexprected Operator: {}", e)),
        };

        let rhs = parse_expr(inner.next().unwrap())?;

        lhs = TypedExpr::unknown(Expr::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        })
    }

    Ok(lhs.expr)
}

fn parse_unary(pair: Pair<Rule>) -> Result<TypedExpr, String> {
    let mut inner = pair.into_inner();
    let first = inner.next().unwrap();

    match first.as_rule() {
        Rule::UnaryOp => {
            let op = match first.as_str() {
                "-" => UnaryOp::Neg,
                "!" => UnaryOp::Not,
                o => return Err(format!("Unexpected Unary Operator: {}", o)),
            };

            let expr = parse_expr(inner.next().unwrap())?;
            Ok(TypedExpr::unknown(Expr::Unary {
                op,
                expr: Box::new(expr),
            }))
        }
        _ => parse_expr(first),
    }
}

fn parse_while(pair: Pair<Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();
    let cond = Box::new(parse_expr(inner.next().unwrap())?);
    let (body, _result) = parse_block(inner.next().unwrap())?;

    Ok(Expr::While { cond, body })
}

fn parse_for(pair: Pair<Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();

    let var = inner.next().unwrap().as_str().to_owned();
    let (start, end) = parse_range(inner.next().unwrap())?;
    let (body, _result) = parse_block(inner.next().unwrap())?;

    Ok(Expr::For {
        var,
        start,
        end,
        body,
    })
}

fn parse_range(pair: Pair<Rule>) -> Result<(Box<TypedExpr>, Box<TypedExpr>), String> {
    if pair.as_rule() != Rule::Range {
        return Err(format!("Expected Range, got {:?}", pair.as_rule()));
    }

    let mut inner = pair.into_inner();

    let start = Box::new(parse_expr(inner.next().ok_or("Missing range start")?)?);

    let end = Box::new(parse_expr(inner.next().ok_or("Missing range end")?)?);

    Ok((start, end))
}

fn parse_call(pair: Pair<Rule>) -> Result<TypedExpr, String> {
    let mut inner = pair.into_inner();
    let first = inner.next().unwrap();

    let mut expr = parse_expr(first)?;

    for arg in inner {
        if arg.as_rule() == Rule::CallArgs {
            let args: Vec<TypedExpr> = arg
                .into_inner()
                .map(|p| parse_expr(p))
                .collect::<Result<_, _>>()?;

            if let Expr::Var(name) = expr.expr {
                expr = TypedExpr::unknown(Expr::Call { name, args })
            } else {
                return Err("expected a named function to be called".to_string());
            }
        }
    }

    Ok(expr)
}

fn parse_literal(pair: Pair<Rule>) -> Result<Expr, String> {
    let inner = pair.into_inner().next().unwrap();
    match inner.as_rule() {
        Rule::Int => Ok(Expr::Int(inner.as_str().parse().unwrap())),
        Rule::Bool => Ok(Expr::Bool(inner.as_str() == "true")),
        Rule::Float => Ok(Expr::Float(inner.as_str().parse().unwrap())),
        Rule::String => {
            let s = inner.as_str().to_string();
            let s = &s[1..s.len() - 1];
            Ok(Expr::Str(s.to_string()))
        }
        Rule::Array => {
            let elements = inner
                .into_inner()
                .map(|p| parse_expr(p))
                .collect::<Result<_, _>>()?;
            Ok(Expr::Array(elements))
        }
        e => Err(format!("Expected a Literal: {:?}", e)),
    }
}

fn parse_access(pair: Pair<Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();
    let name = inner.next().unwrap().as_str().to_string();

    // Trash syntax for idiomacy
    // We first map eval to flesh out all indices
    // And then Box then with the second map
    // ::<> is called the 'turbofish' for some reason
    let indices = inner
        .map(|e| parse_expr(e).map(Box::new))
        .collect::<Result<Vec<Box<TypedExpr>>, String>>()?;

    Ok(Expr::ArrayAccess { name, indices })
}

fn parse_ret(pair: Pair<Rule>) -> Result<Stmt, String> {
    let expr = pair.into_inner().next().unwrap();
    Ok(Stmt::Return(parse_expr(expr)?))
}

fn parse_func(pair: Pair<Rule>) -> Result<Stmt, String> {
    let mut inner = pair.into_inner();
    let name = inner.next().unwrap().as_str().into();

    let mut params: Vec<(String, Type)> = Vec::new();
    let mut ret_type = Type::Unknown;
    let mut body = Vec::new();

    for item in inner {
        match item.as_rule() {
            Rule::Param => {
                let mut param = item.into_inner();
                let param_name = param.next().unwrap().as_str().into();
                let param_type = parse_type(param.next().unwrap())?;
                params.push((param_name, param_type));
            }
            Rule::ReturnType => {
                let ret_pair = item.into_inner().next().unwrap();
                ret_type = parse_type(ret_pair)?;
            }
            Rule::Block => {
                let (mut s, res) = parse_block(item)?;
                if let Some(e) = res {
                    s.push(Stmt::Return(e));
                }

                body = s
            }
            _ => {}
        }
    }
    Ok(Stmt::Function {
        name,
        params,
        body,
        ret_type,
    })
}

fn parse_type(pair: Pair<Rule>) -> Result<Type, String> {
    match pair.as_rule() {
        Rule::Type => parse_type(pair.into_inner().next().unwrap()),
        Rule::IntType => Ok(Type::Int),
        Rule::BoolType => Ok(Type::Bool),
        t => Err(format!("Unexpected type : {:?}", t)),
    }
}

fn parse_block(pair: Pair<Rule>) -> Result<(Vec<Stmt>, Option<TypedExpr>), String> {
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|p| !p.as_str().trim().is_empty())
        .collect();

    let mut stmts = Vec::new();
    let mut trailing: Option<TypedExpr> = None;

    for (i, child) in children.iter().enumerate() {
        let is_last = i == children.len() - 1;
        match child.as_rule() {
            Rule::Stmt => stmts.push(parse_stmt(child.clone())?),
            _ if is_last => trailing = Some(parse_expr(child.clone())?),
            _ => stmts.push(Stmt::Expr(parse_expr(child.clone())?)),
        }
    }

    Ok((stmts, trailing))
}

fn parse_ass(pair: Pair<Rule>) -> Result<Stmt, String> {
    let mut inner = pair.into_inner();
    let name = inner.next().unwrap().as_str().to_string();

    let mut type_val = None;
    let mut val_pair = None;

    for i in inner {
        match i.as_rule() {
            Rule::Type => {
                type_val = Some(parse_type(i)?);
            }

            _ => {
                val_pair = Some(i);
            }
        }
    }

    let value = parse_expr(val_pair.unwrap())?;

    Ok(Stmt::Assignment {
        name,
        type_val,
        value,
    })
}

fn parse_reass(pair: Pair<Rule>) -> Result<Stmt, String> {
    let mut inner = pair.into_inner();

    let target_pair = inner.next().unwrap();
    let value = parse_expr(inner.next().unwrap())?;

    let target = match target_pair.as_rule() {
        Rule::Ident => AssignmentTarget::Ident(target_pair.as_str().to_string()),
        Rule::ArrayAccess => {
            let mut inner = target_pair.into_inner();
            let name = inner.next().unwrap().as_str().to_string();

            let indices: Vec<Box<TypedExpr>> = inner
                .map(|e| parse_expr(e).map(Box::new))
                .collect::<Result<_, _>>()?;

            AssignmentTarget::ArrayAccess { name, indices }
        }
        _ => {
            return Err(format!(
                "Unexpected Assignment Target: {:?}",
                target_pair.as_rule()
            ));
        }
    };

    Ok(Stmt::Reassignment { target, value })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_single(source: &str) -> Stmt {
        parse(source).unwrap().into_iter().next().unwrap()
    }

    pub fn parse_expr_only(source: &str) -> TypedExpr {
        let pairs = LangParser::parse(Rule::Expr, source.trim()).expect("Parsing error");
        parse_expr(pairs.peek().unwrap().clone()).unwrap()
    }

    #[test]
    fn test_assignment_without_type() {
        let stmt = parse_single("let x = 5");

        match stmt {
            Stmt::Assignment { name, type_val, .. } => {
                assert_eq!(name, "x");
                assert!(type_val.is_none());
            }
            _ => panic!("Expected assignment"),
        }
    }

    #[test]
    fn test_assignment_with_type() {
        let stmt = parse_single("let x: int = 5");

        match stmt {
            Stmt::Assignment { name, type_val, .. } => {
                assert_eq!(name, "x");
                assert_eq!(type_val, Some(Type::Int));
            }
            _ => panic!("Expected assignment"),
        }
    }

    #[test]
    fn test_reassignment_ident() {
        let stmt = parse_single("x = 10");

        match stmt {
            Stmt::Reassignment { target, .. } => match target {
                AssignmentTarget::Ident(s) => assert_eq!(s, "x"),
                _ => panic!("Expected ident target"),
            },
            _ => panic!("Expected reassignment"),
        }
    }

    #[test]
    fn test_reassignment_array() {
        let stmt = parse_single("arr[0] = 1");

        match stmt {
            Stmt::Reassignment { target, .. } => match target {
                AssignmentTarget::ArrayAccess { name, indices } => {
                    assert_eq!(name, "arr");
                    assert_eq!(indices.len(), 1);
                }
                _ => panic!("Expected array target"),
            },
            _ => panic!("Expected reassignment"),
        }
    }

    #[test]
    fn test_literal_int() {
        let e = parse_expr_only("5");
        matches!(e.expr, Expr::Int(_));
    }

    #[test]
    fn test_literal_bool() {
        let e = parse_expr_only("true");
        matches!(e.expr, Expr::Bool(_));
    }

    #[test]
    fn test_literal_float() {
        let e = parse_expr_only("3.14");
        matches!(e.expr, Expr::Float(_));
    }

    #[test]
    fn test_literal_string() {
        let e = parse_expr_only("\"hello\"");
        matches!(e.expr, Expr::Str(_));
    }

    #[test]
    fn test_array_literal() {
        let e = parse_expr_only("[1,2,3]");

        match e.expr {
            Expr::Array(elements) => assert_eq!(elements.len(), 3),
            _ => panic!("Expected array"),
        }
    }

    #[test]
    fn test_array_access_single() {
        let e = parse_expr_only("arr[0]");

        match e.expr {
            Expr::ArrayAccess { name, indices } => {
                assert_eq!(name, "arr");
                assert_eq!(indices.len(), 1);
            }
            _ => panic!("Expected array access"),
        }
    }

    #[test]
    fn test_array_access_multi_dim() {
        let e = parse_expr_only("arr[0][1]");

        match e.expr {
            Expr::ArrayAccess { indices, .. } => {
                assert_eq!(indices.len(), 2);
            }
            _ => panic!("Expected array access"),
        }
    }

    #[test]
    fn test_unary_neg() {
        let e = parse_expr_only("-5");

        match e.expr {
            Expr::Unary {
                op: UnaryOp::Neg, ..
            } => {}
            _ => panic!("Expected unary neg"),
        }
    }

    #[test]
    fn test_unary_not() {
        let e = parse_expr_only("!true");

        match e.expr {
            Expr::Unary {
                op: UnaryOp::Not, ..
            } => {}
            _ => panic!("Expected unary not"),
        }
    }

    #[test]
    fn test_binary_add() {
        let e = parse_expr_only("1 + 2");

        match e.expr {
            Expr::Binary {
                op: BinaryOp::Add, ..
            } => {}
            _ => panic!("Expected binary add"),
        }
    }

    #[test]
    fn test_binary_precedence() {
        let e = parse_expr_only("1 + 2 * 3");

        match e.expr {
            Expr::Binary {
                op: BinaryOp::Add,
                rhs,
                ..
            } => match rhs.expr {
                Expr::Binary {
                    op: BinaryOp::Mul, ..
                } => {}
                _ => panic!("Multiplication should bind tighter"),
            },
            _ => panic!("Expected binary"),
        }
    }

    #[test]
    fn test_function_call_simple() {
        let e = parse_expr_only("foo(1,2)");

        match e.expr {
            Expr::Call { name, args } => {
                assert_eq!(name, "foo");
                assert_eq!(args.len(), 2);
            }
            _ => panic!("Expected call"),
        }
    }

    #[test]
    fn test_if_expr() {
        let e = parse_expr_only("if (true) { 1 } else { 2 }");

        match e.expr {
            Expr::If { .. } => {}
            _ => panic!("Expected if"),
        }
    }

    #[test]
    fn test_while_loop() {
        let e = parse_expr_only("while(true){ x = 1 }");

        match e.expr {
            Expr::While { .. } => {}
            _ => panic!("Expected while"),
        }
    }

    #[test]
    fn test_for_loop() {
        let e = parse_expr_only("for i in 1..10 { x = i }");

        match e.expr {
            Expr::For { var, .. } => assert_eq!(var, "i"),
            _ => panic!("Expected for"),
        }
    }

    #[test]
    fn test_block_expr() {
        let e = parse_expr_only("{ let x = 1 }");

        match e.expr {
            Expr::Block { stmts, result } => {
                assert_eq!(stmts.len(), 1);

                match &stmts[0] {
                    Stmt::Assignment { name, value, .. } => {
                        assert_eq!(name, "x");

                        match &value.expr {
                            Expr::Int(1) => {}
                            _ => panic!("Expected integer literal 1 in assignment"),
                        }
                    }
                    _ => panic!("Expected assignment inside block"),
                }
            }
            _ => panic!("Expected block"),
        }
    }

    #[test]
    fn test_function_no_return_type() {
        let stmt = parse_single("fn foo() { return 1 }");

        match stmt {
            Stmt::Function { name, .. } => assert_eq!(name, "foo"),
            _ => panic!("Expected function"),
        }
    }

    #[test]
    fn test_function_with_params() {
        let stmt = parse_single("fn foo(a: int, b: int) { return a }");

        match stmt {
            Stmt::Function { params, .. } => assert_eq!(params.len(), 2),
            _ => panic!("Expected function"),
        }
    }

    #[test]
    fn test_nested_control_flow() {
        let src = r#"
        fn main() {
            for i in 0..10 {
                if (i < 5) {
                    x = i
                } else {
                    x = 0
                }
            }
        }
    "#;

        let program = parse(src).unwrap();
        assert_eq!(program.len(), 1);
    }

    #[test]
    fn test_invalid_syntax() {
        assert!(parse("let = 5").is_err());
    }

    #[test]
    fn test_invalid_call() {
        assert!(parse("(1)(2)").is_err());
    }

    #[test]
    fn test_large_program() {
        let src = r#"
        fn fact(n: int) -> int {
            if (n == 0) {
                return 1
            } else {
                return n * fact(n - 1)
            }
        }

        let x = fact(10)

        for i in 0..10 {
            x = x + i
        }
    "#;

        let program = parse(src).unwrap();
        assert!(program.len() >= 2);
    }

    #[test]
    fn test_parse_typed_function() {
        let source = "fn add(a: int, b: int) -> int { return a + b }";
        let program = parse(source).unwrap();
        if let Stmt::Function {
            name,
            params,
            ret_type,
            ..
        } = &program[0]
        {
            assert_eq!(name, "add");
            assert_eq!(params.len(), 2);
            assert_eq!(params[0], ("a".to_string(), Type::Int));
            assert_eq!(params[1], ("b".to_string(), Type::Int));
            assert_eq!(*ret_type, Type::Int);
        } else {
            panic!("Expected Function");
        }
    }

    #[test]
    fn test_parse_typed_assignment() {
        let source = "let x: int = 42";
        let program = parse(source).unwrap();
        if let Stmt::Assignment {
            name,
            type_val,
            value: _,
        } = &program[0]
        {
            assert_eq!(name, "x");
            assert_eq!(*type_val, Some(Type::Int));
        } else {
            panic!("Expected Assignment");
        }
    }

    #[test]
    fn test_parse_fibonacci() {
        let source = r#"
            fn fib(n: int) -> int {
                if (n < 2) {
                    return n
                } else {
                    return fib(n - 1) + fib(n - 2)
                }
            }
            fib(10);
        "#;
        let program = parse(source).unwrap();
        assert_eq!(program.len(), 2);
    }

    #[test]
    fn test_block_returns_last_expr() {
        let e = parse_expr_only(
            r#"
        {
            let x = 10
            let y = 20
            x + y
        }
        "#,
        );

        match e.expr {
            Expr::Block { stmts, result } => {
                assert_eq!(stmts.len(), 2);
            }
            _ => panic!("Expected block expression"),
        }
    }
}
