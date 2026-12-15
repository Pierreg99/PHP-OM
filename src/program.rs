//! Independent, deliberately bounded MVP language frontend and evaluator.
use std::collections::BTreeMap;

const MAX_SOURCE: usize = 65_536;
const MAX_TOKENS: usize = 512;
const MAX_DEPTH: usize = 32;
const MAX_STEPS: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { PhpSubset, Omega }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault { Syntax, Limit, Overflow, Type, Undefined, Arity, Duplicate }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value { Int(i64), Text(String) }
#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok { Name(String), Var(String), Int(i64), Text(String), Echo, Function, Return, Let, Fn, Print, Add, Sub, Mul, Eq, Lp, Rp, Lb, Rb, Comma, Semi, End }
#[derive(Clone, Debug, PartialEq, Eq)]
struct Token { kind: Tok, start: usize, end: usize }

fn tokenize(source: &str, mode: Mode) -> Result<Vec<Token>, Fault> {
    if source.len() > MAX_SOURCE { return Err(Fault::Limit); }
    let body = if mode == Mode::PhpSubset {
        let t = source.trim_start();
        let b = t.strip_prefix("<?php").ok_or(Fault::Syntax)?;
        if !b.starts_with(char::is_whitespace) { return Err(Fault::Syntax); }
        b
    } else { source };
    let offset = source.len() - body.len();
    let mut it = body.char_indices().peekable();
    let mut out = Vec::new();
    while let Some((start, c)) = it.next() {
        if c.is_whitespace() { continue; }
        let kind = match c {
            '0'..='9' => {
                let mut n = c.to_string();
                while matches!(it.peek(), Some((_, x)) if x.is_ascii_digit()) { n.push(it.next().unwrap().1); }
                Tok::Int(n.parse().map_err(|_| Fault::Overflow)?)
            }
            '\'' => {
                let mut s = String::new();
                loop {
                    match it.next().map(|(_, x)| x) {
                        Some('\'') => break,
                        Some('\\') => match it.next().map(|(_, x)| x) {
                            Some(x @ ('\\' | '\'')) => s.push(x),
                            _ => return Err(Fault::Syntax),
                        },
                        Some(x) => s.push(x),
                        None => return Err(Fault::Syntax),
                    }
                }
                Tok::Text(s)
            }
            '$' | 'a'..='z' | 'A'..='Z' | '_' => {
                let var = c == '$';
                let mut n = if var {
                    if mode != Mode::PhpSubset { return Err(Fault::Syntax); }
                    match it.next().map(|(_, x)| x) {
                        Some(x) if x.is_ascii_alphabetic() || x == '_' => x.to_string(),
                        _ => return Err(Fault::Syntax),
                    }
                } else { c.to_string() };
                while matches!(it.peek(), Some((_, x)) if x.is_ascii_alphanumeric() || *x == '_') { n.push(it.next().unwrap().1); }
                if var { Tok::Var(n) } else { match (mode, n.as_str()) {
                    (Mode::PhpSubset, "echo") => Tok::Echo,
                    (Mode::PhpSubset, "function") => Tok::Function,
                    (Mode::Omega, "let") => Tok::Let,
                    (Mode::Omega, "fn") => Tok::Fn,
                    (Mode::Omega, "print") => Tok::Print,
                    (_, "return") => Tok::Return,
                    _ => Tok::Name(n),
                }}
            }
            '+' => Tok::Add, '-' => Tok::Sub, '*' => Tok::Mul, '=' => Tok::Eq,
            '(' => Tok::Lp, ')' => Tok::Rp, '{' => Tok::Lb, '}' => Tok::Rb,
            ',' => Tok::Comma, ';' => Tok::Semi,
            _ => return Err(Fault::Syntax),
        };
        if out.len() >= MAX_TOKENS { return Err(Fault::Limit); }
        let end = it.peek().map_or(body.len(), |(i, _)| *i);
        out.push(Token { kind, start: offset + start, end: offset + end });
    }
    out.push(Token { kind: Tok::End, start: source.len(), end: source.len() });
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op { Add, Sub, Mul }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr { Lit(Value), Var(String), Neg(Box<Expr>), Bin(Op, Box<Expr>, Box<Expr>), Call(String, Vec<Expr>) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt { Assign(String, Expr), Output(Expr), Function(String, Vec<String>, Expr) }
struct Parser { tokens: Vec<Token>, pos: usize, mode: Mode }
impl Parser {
    fn peek(&self) -> &Tok { &self.tokens[self.pos].kind }
    fn take(&mut self) -> Tok {
        let t = self.peek().clone();
        if t != Tok::End { self.pos += 1; }
        t
    }
    fn need(&mut self, t: Tok) -> Result<(), Fault> {
        if self.take() == t { Ok(()) } else { Err(Fault::Syntax) }
    }
    fn variable(&mut self) -> Result<String, Fault> {
        match (self.mode, self.take()) {
            (Mode::PhpSubset, Tok::Var(n)) | (Mode::Omega, Tok::Name(n)) => Ok(n),
            _ => Err(Fault::Syntax),
        }
    }
    fn expr(&mut self, min: u8, depth: usize) -> Result<Expr, Fault> {
        if depth > MAX_DEPTH { return Err(Fault::Limit); }
        let mut lhs = match self.take() {
            Tok::Int(n) => Expr::Lit(Value::Int(n)),
            Tok::Text(s) => Expr::Lit(Value::Text(s)),
            Tok::Var(n) => Expr::Var(n),
            Tok::Sub => Expr::Neg(Box::new(self.expr(3, depth + 1)?)),
            Tok::Lp => { let x = self.expr(0, depth + 1)?; self.need(Tok::Rp)?; x }
            Tok::Name(n) if self.peek() == &Tok::Lp => {
                self.take();
                let mut args = Vec::new();
                if self.peek() != &Tok::Rp {
                    loop {
                        args.push(self.expr(0, depth + 1)?);
                        if self.peek() != &Tok::Comma { break; }
                        self.take();
                    }
                }
                self.need(Tok::Rp)?;
                Expr::Call(n, args)
            }
            Tok::Name(n) if self.mode == Mode::Omega => Expr::Var(n),
            _ => return Err(Fault::Syntax),
        };
        loop {
            let (prec, op) = match self.peek() {
                Tok::Add => (1, Op::Add), Tok::Sub => (1, Op::Sub), Tok::Mul => (2, Op::Mul),
                _ => break,
            };
            if prec < min { break; }
            self.take();
            let rhs = self.expr(prec + 1, depth + 1)?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn stmt(&mut self) -> Result<Stmt, Fault> {
        match self.peek() {
            Tok::Echo | Tok::Print => {
                self.take(); let e = self.expr(0, 0)?; self.need(Tok::Semi)?; Ok(Stmt::Output(e))
            }
            Tok::Function | Tok::Fn => {
                self.take();
                let Tok::Name(name) = self.take() else { return Err(Fault::Syntax); };
                self.need(Tok::Lp)?;
                let mut params = Vec::new();
                if self.peek() != &Tok::Rp {
                    loop {
                        let p = self.variable()?;
                        if params.contains(&p) { return Err(Fault::Duplicate); }
                        params.push(p);
                        if self.peek() != &Tok::Comma { break; }
                        self.take();
                    }
                }
                self.need(Tok::Rp)?; self.need(Tok::Lb)?; self.need(Tok::Return)?;
                let body = self.expr(0, 0)?;
                self.need(Tok::Semi)?; self.need(Tok::Rb)?;
                Ok(Stmt::Function(name, params, body))
            }
            Tok::Var(_) | Tok::Let => {
                if self.peek() == &Tok::Let { self.take(); }
                let n = self.variable()?; self.need(Tok::Eq)?;
                let e = self.expr(0, 0)?; self.need(Tok::Semi)?;
                Ok(Stmt::Assign(n, e))
            }
            _ => Err(Fault::Syntax),
        }
    }
}

pub fn parse(source: &str, mode: Mode) -> Result<Vec<Stmt>, Fault> {
    let mut p = Parser { tokens: tokenize(source, mode)?, pos: 0, mode };
    let mut out = Vec::new();
    while p.peek() != &Tok::End { out.push(p.stmt()?); }
    Ok(out)
}

type Env = BTreeMap<String, Value>;
type Functions<'a> = BTreeMap<&'a str, (&'a [String], &'a Expr)>;

fn eval(e: &Expr, env: &Env, funcs: &Functions<'_>, steps: &mut usize, depth: usize) -> Result<Value, Fault> {
    if depth > MAX_DEPTH || *steps == 0 { return Err(Fault::Limit); }
    *steps -= 1;
    match e {
        Expr::Lit(v) => Ok(v.clone()),
        Expr::Var(n) => env.get(n).cloned().ok_or(Fault::Undefined),
        Expr::Neg(e) => {
            let Value::Int(v) = eval(e, env, funcs, steps, depth + 1)? else { return Err(Fault::Type); };
            Ok(Value::Int(v.checked_neg().ok_or(Fault::Overflow)?))
        }
        Expr::Bin(op, a, b) => {
            let Value::Int(a) = eval(a, env, funcs, steps, depth + 1)? else { return Err(Fault::Type); };
            let Value::Int(b) = eval(b, env, funcs, steps, depth + 1)? else { return Err(Fault::Type); };
            let n = match op { Op::Add => a.checked_add(b), Op::Sub => a.checked_sub(b), Op::Mul => a.checked_mul(b) };
            Ok(Value::Int(n.ok_or(Fault::Overflow)?))
        }
        Expr::Call(name, args) => {
            let (params, body) = funcs.get(name.as_str()).copied().ok_or(Fault::Undefined)?;
            if params.len() != args.len() { return Err(Fault::Arity); }
            let mut local = Env::new();
            for (p, arg) in params.iter().zip(args) {
                local.insert(p.clone(), eval(arg, env, funcs, steps, depth + 1)?);
            }
            eval(body, &local, funcs, steps, depth + 1)
        }
    }
}
pub fn execute_program(source: &str, mode: Mode) -> Result<String, Fault> {
    let ast = parse(source, mode)?;
    let mut funcs = Functions::new();
    for s in &ast {
        if let Stmt::Function(n, args, body) = s {
            if funcs.insert(n.as_str(), (args.as_slice(), body)).is_some() { return Err(Fault::Duplicate); }
        }
    }
    let mut env = Env::new();
    let mut steps = MAX_STEPS;
    let mut output = String::new();
    for s in &ast {
        match s {
            Stmt::Assign(n, e) => { env.insert(n.clone(), eval(e, &env, &funcs, &mut steps, 0)?); }
            Stmt::Output(e) => {
                let v = match eval(e, &env, &funcs, &mut steps, 0)? { Value::Int(n) => n.to_string(), Value::Text(s) => s };
                if output.len() + v.len() > MAX_SOURCE { return Err(Fault::Limit); }
                output.push_str(&v);
            }
            Stmt::Function(..) => {}
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn php(s: &str) -> Result<String, Fault> { execute_program(s, Mode::PhpSubset) }
    #[test] fn precedence() { assert_eq!(php("<?php echo 2+3*4; echo (2+3)*4;"), Ok("1420".into())); }
    #[test] fn variables() { assert_eq!(php("<?php $n=6; $n=$n*7; echo $n;"), Ok("42".into())); }
    #[test] fn functions() { assert_eq!(php("<?php function twice($x){return $x*2;} echo twice(21);"), Ok("42".into())); }
    #[test] fn native() { assert_eq!(execute_program("fn twice(x){return x*2;} let n=21; print twice(n);", Mode::Omega), Ok("42".into())); }
    #[test] fn spans_and_utf8() {
        let tokens = tokenize("<?php echo '雪';", Mode::PhpSubset).unwrap();
        assert_eq!((tokens[1].start,tokens[1].end), (11,16));
        assert_eq!(php("<?php echo '雪';"), Ok("雪".into()));
    }
    #[test] fn escapes() { assert_eq!(php(r"<?php echo 'a\'b\\c';"), Ok("a'b\\c".into())); }
    #[test] fn scope_arity() {
        assert_eq!(php("<?php $x=1; function f(){return $x;} echo f();"), Err(Fault::Undefined));
        assert_eq!(php("<?php function f($x){return $x;} echo f();"), Err(Fault::Arity));
    }
    #[test] fn invalid_and_duplicate() {
        assert_eq!(php("<?php echo system('id');"), Err(Fault::Undefined));
        assert_eq!(php("<?php function f($x,$x){return $x;}"), Err(Fault::Duplicate));
        assert_eq!(php("<?php echo 1"), Err(Fault::Syntax));
    }
    #[test] fn checked_arithmetic() {
        assert_eq!(php("<?php echo 9223372036854775807+1;"), Err(Fault::Overflow));
        assert_eq!(php("<?php echo 'a'+1;"), Err(Fault::Type));
        assert_eq!(php("<?php echo -2*3;"), Ok("-6".into()));
    }
    #[test] fn bounded() {
        assert_eq!(php("<?php function f(){return f();} echo f();"), Err(Fault::Limit));
        assert_eq!(php(&format!("<?php echo {}1{};", "(".repeat(40), ")".repeat(40))), Err(Fault::Limit));
        assert_eq!(php(&format!("<?php echo {};", "1+".repeat(300))), Err(Fault::Limit));
    }
}
