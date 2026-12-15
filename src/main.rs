use std::io::{self, Read};
fn main() {
    let mut source = String::new();
    if io::stdin().take(65537).read_to_string(&mut source).is_err() {
        eprintln!("invalid UTF-8 input"); std::process::exit(2);
    }
    match php_om::execute(&source) {
        Ok(v) => print!("{v}"),
        Err(e) => { eprintln!("{e:?}"); std::process::exit(1); }
    }
}
