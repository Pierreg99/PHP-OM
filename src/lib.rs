#[derive(Debug, PartialEq, Eq)]
pub enum Error { Syntax, Overflow, Limit }

pub fn execute(source: &str) -> Result<String, Error> {
    if source.len() > 65536 { return Err(Error::Limit); }
    let body = source.trim().strip_prefix("<?php").ok_or(Error::Syntax)?;
    if !body.starts_with(char::is_whitespace) { return Err(Error::Syntax); }
    let body = body.trim();
    let expr = body.strip_prefix("echo").ok_or(Error::Syntax)?;
    if !expr.starts_with(char::is_whitespace) { return Err(Error::Syntax); }
    let expr = expr.trim().strip_suffix(';').ok_or(Error::Syntax)?.trim();
    if let Some(inner) = expr.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        if inner.chars().any(|c| matches!(c, '\'' | '\\')) { return Err(Error::Syntax); }
        return Ok(inner.to_owned());
    }
    let mut parts = expr.split('+');
    let mut value = parts.next().ok_or(Error::Syntax)?.trim().parse::<i64>().map_err(|_| Error::Syntax)?;
    for part in parts {
        let n = part.trim().parse::<i64>().map_err(|_| Error::Syntax)?;
        value = value.checked_add(n).ok_or(Error::Overflow)?;
    }
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn echo() {
        assert_eq!(execute("<?php echo 'hello';"), Ok("hello".into()));
        assert_eq!(execute("<?php echo 2 + 3;"), Ok("5".into()));
    }
    #[test] fn reject() {
        assert_eq!(execute("<?php system('id');"), Err(Error::Syntax));
        assert_eq!(execute("<?php echo 1; echo 2;"), Err(Error::Syntax));
    }
    #[test] fn overflow() { assert_eq!(execute("<?php echo 9223372036854775807 + 1;"), Err(Error::Overflow)); }
}

pub mod wire;
pub mod lexer;

pub mod program;

pub mod vm;

pub mod abi;
