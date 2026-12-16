//! In-memory typed bytecode; no external bytecode loader or JIT.
use crate::program::{self, Expr, Fault, Mode, Op, Stmt, Value};
use std::{collections::BTreeMap, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
enum Ins { Const(Value), Load(String), Store(String), Neg, Bin(Op), Array(usize), Index, Out, Call(String,usize), JFalse(usize), Jump(usize), Return, Halt }
struct Function { params: Vec<String>, code: Vec<Ins> }
struct Module { main: Vec<Ins>, functions: BTreeMap<String, Function> }

fn expr(e: &Expr, out: &mut Vec<Ins>, depth: usize) -> Result<(), Fault> {
    if depth > 32 { return Err(Fault::Limit); }
    match e {
        Expr::Lit(v) => out.push(Ins::Const(v.clone())),
        Expr::Var(n) => out.push(Ins::Load(n.clone())),
        Expr::Neg(e) => { expr(e,out,depth+1)?; out.push(Ins::Neg); }
        Expr::Bin(op,a,b) => { expr(a,out,depth+1)?; expr(b,out,depth+1)?; out.push(Ins::Bin(op.clone())); }
        Expr::Array(items) => { for item in items { expr(item,out,depth+1)?; } out.push(Ins::Array(items.len())); }
        Expr::Index(a,k) => { expr(a,out,depth+1)?; expr(k,out,depth+1)?; out.push(Ins::Index); }
        Expr::Call(n,args) => { for a in args { expr(a,out,depth+1)?; } out.push(Ins::Call(n.clone(),args.len())); }
    }
    Ok(())
}
fn block(stmts: &[Stmt], out: &mut Vec<Ins>) -> Result<(), Fault> {
    for s in stmts {
        match s {
            Stmt::Assign(n,e) => { expr(e,out,0)?; out.push(Ins::Store(n.clone())); }
            Stmt::Output(e) => { expr(e,out,0)?; out.push(Ins::Out); }
            Stmt::Function(..) => {}
            Stmt::If(c,yes,no) => {
                expr(c,out,0)?;
                let j = out.len(); out.push(Ins::JFalse(0));
                block(yes,out)?;
                let end = out.len(); out.push(Ins::Jump(0));
                out[j] = Ins::JFalse(out.len());
                block(no,out)?;
                out[end] = Ins::Jump(out.len());
            }
            Stmt::While(c,body) => {
                let start = out.len(); expr(c,out,0)?;
                let j = out.len(); out.push(Ins::JFalse(0));
                block(body,out)?; out.push(Ins::Jump(start));
                out[j] = Ins::JFalse(out.len());
            }
        }
    }
    Ok(())
}
fn compile(source: &str, mode: Mode) -> Result<Module, Fault> {
    let ast = program::parse(source,mode)?;
    let mut m = Module { main: Vec::new(), functions: BTreeMap::new() };
    for s in &ast {
        if let Stmt::Function(n,p,e) = s {
            let mut code = Vec::new();
            expr(e,&mut code,0)?; code.push(Ins::Return);
            if m.functions.insert(n.clone(), Function { params:p.clone(), code }).is_some() { return Err(Fault::Duplicate); }
        }
    }
    block(&ast,&mut m.main)?; m.main.push(Ins::Halt);
    Ok(m)
}
type Env = BTreeMap<String, Value>;
fn pop(stack: &mut Vec<Value>) -> Result<Value, Fault> { stack.pop().ok_or(Fault::Syntax) }
fn take(stack: &mut Vec<Value>, n: usize) -> Result<Vec<Value>, Fault> {
    let at = stack.len().checked_sub(n).ok_or(Fault::Syntax)?;
    Ok(stack.split_off(at))
}
fn run(code: &[Ins], mut env: Env, m: &Module, output: &mut String, fuel: &mut usize, depth: usize) -> Result<Option<Value>, Fault> {
    if depth > 32 { return Err(Fault::Limit); }
    let mut stack = Vec::new();
    let mut pc = 0;
    loop {
        program::tick(fuel)?;
        let ins = code.get(pc).ok_or(Fault::Syntax)?; pc += 1;
        match ins {
            Ins::Const(v) => stack.push(v.clone()),
            Ins::Load(n) => stack.push(env.get(n).cloned().ok_or(Fault::Undefined)?),
            Ins::Store(n) => { env.insert(n.clone(),pop(&mut stack)?); }
            Ins::Neg => { let v = pop(&mut stack)?; stack.push(program::neg(v)?); }
            Ins::Bin(op) => { let b = pop(&mut stack)?; let a = pop(&mut stack)?; stack.push(program::arithmetic(op,a,b)?); }
            Ins::Array(n) => { let a = take(&mut stack,*n)?; stack.push(Value::Array(Rc::new(a))); }
            Ins::Index => { let k = pop(&mut stack)?; let a = pop(&mut stack)?; stack.push(program::index(a,k)?); }
            Ins::Out => program::append(output,pop(&mut stack)?)?,
            Ins::JFalse(to) => { if !program::truth(&pop(&mut stack)?) { pc = *to; } }
            Ins::Jump(to) => pc = *to,
            Ins::Call(n,argc) => {
                let f = m.functions.get(n).ok_or(Fault::Undefined)?;
                if f.params.len() != *argc { return Err(Fault::Arity); }
                let args = take(&mut stack,*argc)?;
                let local = f.params.iter().cloned().zip(args).collect();
                let v = run(&f.code,local,m,output,fuel,depth+1)?.ok_or(Fault::Syntax)?;
                stack.push(v);
            }
            Ins::Return => { let v = pop(&mut stack)?; if !stack.is_empty() { return Err(Fault::Syntax); } return Ok(Some(v)); }
            Ins::Halt => { if !stack.is_empty() { return Err(Fault::Syntax); } return Ok(None); }
        }
        if stack.len() > 512 { return Err(Fault::Limit); }
    }
}
pub fn execute_vm(source: &str, mode: Mode) -> Result<String, Fault> {
    let m = compile(source,mode)?;
    let mut output = String::new(); let mut fuel = 10_000;
    run(&m.main,Env::new(),&m,&mut output,&mut fuel,0)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lowering() {
        let m = compile("<?php echo 2+3*4;",Mode::PhpSubset).unwrap();
        assert_eq!(m.main,vec![Ins::Const(Value::Int(2)),Ins::Const(Value::Int(3)),Ins::Const(Value::Int(4)),Ins::Bin(Op::Mul),Ins::Bin(Op::Add),Ins::Out,Ins::Halt]);
    }
    #[test] fn malformed_internal_code() {
        let m = Module { main: Vec::new(), functions: BTreeMap::new() };
        assert_eq!(run(&[Ins::Jump(99)],Env::new(),&m,&mut String::new(),&mut 10,0),Err(Fault::Syntax));
        assert_eq!(run(&[Ins::Out],Env::new(),&m,&mut String::new(),&mut 10,0),Err(Fault::Syntax));
    }
}
