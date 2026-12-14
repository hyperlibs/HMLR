//! HMLR .fx Policy & Expression Parser
//! Zero-dependency native Rust front-end for both:
//! 1. Declarative `@fx <name> <version>` key-value policy files (e.g. `hx-users.fx`)
//! 2. Bounded functional `.fx` pipeline expressions lowered into HIRNode.

use crate::hir::{HIREnv, HIREvaluator, HIRNode, HIRVal};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct FxPolicyDocument {
    pub name: String,
    pub version: String,
    pub rules: HashMap<String, String>,
    pub errors: Vec<String>,
}

/// Parses a declarative `.fx` policy file (`@fx hx-users 1.0` + `key: value` rules).
pub fn parse_fx_policy(source: &str) -> FxPolicyDocument {
    let mut name = String::new();
    let mut version = String::from("1.0");
    let mut rules = HashMap::new();
    let mut errors = Vec::new();
    let mut saw_header = false;

    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        if line.contains("eval(") || line.contains("new Function(") {
            errors.push(format!("line {}: forbidden dynamic code evaluation in .fx", line_no));
            continue;
        }
        if let Some(rest) = line.strip_prefix("@fx ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.is_empty() {
                errors.push(format!("line {}: expected `@fx <name> [version]`", line_no));
            } else {
                saw_header = true;
                name = parts[0].to_string();
                if parts.len() > 1 {
                    version = parts[1].to_string();
                }
            }
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            errors.push(format!(
                "line {}: TOML/INI section '{}' is invalid in .fx policy; use `@fx <name> 1.0` + flat `key: value` rules",
                line_no, line
            ));
            continue;
        }
        if let Some(colon_idx) = line.find(':') {
            let key = line[..colon_idx].trim();
            let val = line[colon_idx + 1..].trim();
            if key.is_empty() {
                errors.push(format!("line {}: empty key in .fx policy", line_no));
            } else {
                rules.insert(key.to_string(), val.to_string());
            }
        } else {
            errors.push(format!("line {}: expected `key: value` rule, found '{}'", line_no, line));
        }
    }

    if !saw_header && rules.is_empty() && errors.is_empty() {
        errors.push("empty .fx policy document".to_string());
    }

    FxPolicyDocument {
        name,
        version,
        rules,
        errors,
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Bool(bool),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    EqEq,
    NotEq,
    Gt,
    Lt,
    Pipe,
    LParen,
    RParen,
    Eq,
}

fn tokenize_fx(input: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '"' {
            i += 1;
            let start = i;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i >= chars.len() {
                return Err("Unterminated string literal".to_string());
            }
            out.push(Tok::Str(chars[start..i].iter().collect()));
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n = s.parse::<f64>().map_err(|_| format!("Invalid number '{}'", s))?;
            out.push(Tok::Num(n));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            match word.as_str() {
                "true" => out.push(Tok::Bool(true)),
                "false" => out.push(Tok::Bool(false)),
                _ => out.push(Tok::Ident(word)),
            }
            continue;
        }
        if i + 1 < chars.len() {
            let pair: String = chars[i..i + 2].iter().collect();
            match pair.as_str() {
                "==" => { out.push(Tok::EqEq); i += 2; continue; }
                "!=" => { out.push(Tok::NotEq); i += 2; continue; }
                "|>" => { out.push(Tok::Pipe); i += 2; continue; }
                _ => {}
            }
        }
        match ch {
            '+' => out.push(Tok::Plus),
            '-' => out.push(Tok::Minus),
            '*' => out.push(Tok::Star),
            '/' => out.push(Tok::Slash),
            '>' => out.push(Tok::Gt),
            '<' => out.push(Tok::Lt),
            '(' => out.push(Tok::LParen),
            ')' => out.push(Tok::RParen),
            '=' => out.push(Tok::Eq),
            _ => return Err(format!("Unexpected character '{}'", ch)),
        }
        i += 1;
    }
    Ok(out)
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<HIRNode, String> {
        if let Some(Tok::Ident(kw)) = self.peek() {
            if kw == "let" {
                self.next();
                let name = match self.next() {
                    Some(Tok::Ident(id)) => id,
                    _ => return Err("Expected identifier after `let`".to_string()),
                };
                if self.next() != Some(Tok::Eq) {
                    return Err("Expected `=` after let binding name".to_string());
                }
                let val = self.parse_expr()?;
                match self.next() {
                    Some(Tok::Ident(in_kw)) if in_kw == "in" => {}
                    _ => return Err("Expected `in` in `let ... in ...` expression".to_string()),
                }
                let body = self.parse_expr()?;
                return Ok(HIRNode::Let {
                    name,
                    val: Box::new(val),
                    body: Box::new(body),
                });
            }
            if kw == "if" {
                self.next();
                let cond = self.parse_expr()?;
                match self.next() {
                    Some(Tok::Ident(t)) if t == "then" => {}
                    _ => return Err("Expected `then` after if condition".to_string()),
                }
                let then_branch = self.parse_expr()?;
                match self.next() {
                    Some(Tok::Ident(e)) if e == "else" => {}
                    _ => return Err("Expected `else` after then branch".to_string()),
                }
                let else_branch = self.parse_expr()?;
                return Ok(HIRNode::If {
                    cond: Box::new(cond),
                    then_branch: Box::new(then_branch),
                    else_branch: Box::new(else_branch),
                });
            }
        }
        self.parse_pipe()
    }

    fn parse_pipe(&mut self) -> Result<HIRNode, String> {
        let mut node = self.parse_cmp()?;
        while self.peek() == Some(&Tok::Pipe) {
            self.next();
            let fn_name = match self.next() {
                Some(Tok::Ident(id)) => id,
                _ => return Err("Expected function identifier after `|>`".to_string()),
            };
            node = HIRNode::Apply {
                fn_name,
                arg: Box::new(node),
            };
        }
        Ok(node)
    }

    fn parse_cmp(&mut self) -> Result<HIRNode, String> {
        let mut left = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Tok::EqEq) => "==",
                Some(Tok::NotEq) => "!=",
                Some(Tok::Gt) => ">",
                Some(Tok::Lt) => "<",
                _ => break,
            };
            self.next();
            let right = self.parse_add()?;
            left = HIRNode::BinOp {
                op: op.to_string(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<HIRNode, String> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => "+",
                Some(Tok::Minus) => "-",
                _ => break,
            };
            self.next();
            let right = self.parse_mul()?;
            left = HIRNode::BinOp {
                op: op.to_string(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<HIRNode, String> {
        let mut left = self.parse_primary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Star) => "*",
                Some(Tok::Slash) => "/",
                _ => break,
            };
            self.next();
            let right = self.parse_primary()?;
            left = HIRNode::BinOp {
                op: op.to_string(),
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<HIRNode, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(HIRNode::Const(HIRVal::Number(n))),
            Some(Tok::Str(s)) => Ok(HIRNode::Const(HIRVal::Str(s))),
            Some(Tok::Bool(b)) => Ok(HIRNode::Const(HIRVal::Bool(b))),
            Some(Tok::LParen) => {
                let inner = self.parse_expr()?;
                if self.next() != Some(Tok::RParen) {
                    return Err("Expected `)`".to_string());
                }
                Ok(inner)
            }
            Some(Tok::Ident(id)) => {
                if self.peek() == Some(&Tok::LParen) {
                    self.next();
                    let arg = self.parse_expr()?;
                    if self.next() != Some(Tok::RParen) {
                        return Err("Expected `)` after argument".to_string());
                    }
                    match id.as_str() {
                        "Ok" => Ok(HIRNode::ResultOk(Box::new(arg))),
                        "Err" => Ok(HIRNode::ResultErr(Box::new(arg))),
                        _ => Ok(HIRNode::Apply {
                            fn_name: id,
                            arg: Box::new(arg),
                        }),
                    }
                } else {
                    Ok(HIRNode::Var(id))
                }
            }
            other => Err(format!("Unexpected token {:?}", other)),
        }
    }
}

/// Parses and lowers an `.fx` functional expression into `HIRNode`.
pub fn parse_fx_expr(source: &str) -> Result<HIRNode, String> {
    let toks = tokenize_fx(source)?;
    if toks.is_empty() {
        return Err("Empty .fx expression".to_string());
    }
    let mut parser = Parser { toks: &toks, pos: 0 };
    let ast = parser.parse_expr()?;
    if parser.pos != parser.toks.len() {
        return Err(format!("Trailing tokens at position {}", parser.pos));
    }
    Ok(ast)
}

/// Convenience helper parsing and evaluating an `.fx` expression in a fresh environment.
pub fn eval_fx_expr(source: &str) -> Result<HIRVal, String> {
    let ast = parse_fx_expr(source)?;
    let mut env = HIREnv::new();
    HIREvaluator::eval(&ast, &mut env)
}
