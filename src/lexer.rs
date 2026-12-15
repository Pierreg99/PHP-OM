//! Experimental lexer for an arithmetic and echo subset.
#[derive(Debug, PartialEq, Eq)]
pub enum Token { Echo, Int(i64), Plus, Minus, Star, Left, Right, Semi }
#[derive(Debug, PartialEq, Eq)]
pub enum LexError { Invalid, Limit }
pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    if source.len() > 65536 { return Err(LexError::Limit); }
    let mut chars = source.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        let token = match c {
            c if c.is_ascii_whitespace() => continue,
            '0'..='9' => {
                let mut n = c.to_string();
                while matches!(chars.peek(), Some(c) if c.is_ascii_digit()) { n.push(chars.next().unwrap()); }
                Token::Int(n.parse().map_err(|_| LexError::Invalid)?)
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let mut name = c.to_string();
                while matches!(chars.peek(), Some(c) if c.is_ascii_alphanumeric() || *c == '_') { name.push(chars.next().unwrap()); }
                if name != "echo" { return Err(LexError::Invalid); }
                Token::Echo
            }
            '+' => Token::Plus, '-' => Token::Minus, '*' => Token::Star,
            '(' => Token::Left, ')' => Token::Right, ';' => Token::Semi,
            _ => return Err(LexError::Invalid),
        };
        if out.len() >= 4096 { return Err(LexError::Limit); }
        out.push(token);
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tokens() { assert_eq!(lex("echo 12 + (3*4);"), Ok(vec![Token::Echo,Token::Int(12),Token::Plus,Token::Left,Token::Int(3),Token::Star,Token::Int(4),Token::Right,Token::Semi])); }
    #[test] fn rejects() {
        assert_eq!(lex("echofoo 1;"), Err(LexError::Invalid));
        assert_eq!(lex(&"+".repeat(4097)), Err(LexError::Limit));
    }
}
