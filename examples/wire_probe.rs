//! Trusted local CLI fixture: binary stdin/stdout, no network or shell.
use std::io::{self, Read, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "emit" => io::stdout().write_all(&php_om::abi::hello())?,
        [cmd] if cmd == "accept" => {
            let mut input = Vec::new();
            io::stdin().take(65_549).read_to_end(&mut input)?;
            if !php_om::abi::accept_hello(&input) {
                return Err("invalid hello".into());
            }
            io::stdout().write_all(b"OK\n")?;
        }
        _ => return Err("usage: wire_probe emit|accept".into()),
    }
    Ok(())
}
