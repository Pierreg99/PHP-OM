use std::io::{self, Read};
use php_om::program::{execute_program, Mode};
use php_om::vm::execute_vm;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut source = String::new();
    if io::stdin().take(65537).read_to_string(&mut source).is_err() {
        eprintln!("invalid UTF-8 input"); std::process::exit(2);
    }
    let result = match args.as_slice() {
        [] => php_om::execute(&source).map_err(|e| format!("{e:?}")),
        [flag] if flag == "--php-subset" => execute_program(&source, Mode::PhpSubset).map_err(|e| format!("{e:?}")),
        [flag] if flag == "--omega" => execute_program(&source, Mode::Omega).map_err(|e| format!("{e:?}")),
        [flag] if flag == "--php-vm" => execute_vm(&source, Mode::PhpSubset).map_err(|e| format!("{e:?}")),
        [flag] if flag == "--omega-vm" => execute_vm(&source, Mode::Omega).map_err(|e| format!("{e:?}")),
        _ => { eprintln!("usage: php-om [--php-subset|--omega|--php-vm|--omega-vm] < source"); std::process::exit(2); }
    };
    match result {
        Ok(v) => print!("{v}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1); }
    }
}
