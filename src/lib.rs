// TODO: remove me
// #![allow(dead_code)]

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    LessThan,
    GreaterThan,
    Text(&'a str),
}

pub struct Lexer<'a> {
    rest: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { rest: input }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let c = self.rest.chars().next()?;
        match c {
            '<' if !self.rest.starts_with("<<") => {
                self.rest = &self.rest[1..];
                Some(Token::LessThan)
            }
            '>' if !self.rest.starts_with(">>") => {
                self.rest = &self.rest[1..];
                Some(Token::GreaterThan)
            }
            _ => {
                let mut bracket_i = 0;
                loop {
                    bracket_i = self.rest[bracket_i..]
                        .find(['<', '>'])
                        .unwrap_or(self.rest.len());
                    if !self.rest[bracket_i..].starts_with("<<")
                        && !self.rest[bracket_i..].starts_with(">>")
                    {
                        break; // not an escape sequence, so break
                    }
                    // NOTE: we know the string has atleast two chars,
                    // so it is safe to increment by 2
                    bracket_i += 2;
                }
                let token = Token::Text(&self.rest[..bracket_i]);
                self.rest = &self.rest[bracket_i..];
                Some(token)
            }
        }
    }
}
