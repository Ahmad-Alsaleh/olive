// TODO: remove me
#![allow(dead_code)]

use crate::lex::{Lexer, Token};

#[derive(Debug, PartialEq)]
enum Node<'a> {
    Text(&'a str),
    StyleOpener(&'a str),
    StyleCloser(&'a str),
}

struct Parser<'a> {
    lexer: Lexer<'a>,
}

impl<'a> Parser<'a> {
    fn new(lexer: Lexer<'a>) -> Self {
        Self { lexer }
    }
}

impl<'a> Iterator for Parser<'a> {
    // TODO: use better errors that useful for the lib client to debug
    type Item = Result<Node<'a>, ()>;

    /// Should not call `next()` again after an error was returned
    fn next(&mut self) -> Option<Self::Item> {
        let token = self.lexer.next()?;
        match token {
            Token::LessThan => {
                let (a, b) = (self.lexer.next(), self.lexer.next());
                match (a, b) {
                    (Some(Token::Text(style)), Some(Token::GreaterThan)) => {
                        Some(Ok(Node::StyleOpener(style)))
                    }
                    // TODO: we can give more specific errors here (eg the exact cause)
                    _ => Some(Err(())),
                }
            }
            Token::GreaterThan => Some(Err(())),
            Token::SlashedLessThan => {
                let (a, b) = (self.lexer.next(), self.lexer.next());
                match (a, b) {
                    (Some(Token::Text(style)), Some(Token::GreaterThan)) => {
                        Some(Ok(Node::StyleCloser(style)))
                    }
                    // TODO: we can give more specific errors here (eg the exact cause)
                    _ => Some(Err(())),
                }
            }
            Token::Text(text) => Some(Ok(Node::Text(text))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_closing_tag_opener() {
        let lexer = Lexer::new("<");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("<red");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("<red<");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("<red</");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));
    }

    #[test]
    // TODO: rename tag_colser/opener to style_closer/opener (or maybe the other way round, i like
    // the name tag, think of it)
    fn not_closing_tag_closer() {
        let lexer = Lexer::new("</");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("</red");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("</red<");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("</red</");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("</</");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("</<");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));
    }

    #[test]
    fn unnamed_tag_closer() {
        // TODO: handle unnamed tag closers in the parser logic
        // TODO: maybe StyleCloser should wrap an Option
        let lexer = Lexer::new("</>");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser(""))));
    }

    #[test]
    fn missing_style_name_in_tag_opener() {
        let lexer = Lexer::new("<>");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));
    }

    #[test]
    fn not_opening_a_tag() {
        let lexer = Lexer::new(">");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Err(())));

        let lexer = Lexer::new("red>");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(parser.next(), Some(Err(())));
    }

    #[test]
    fn a_long_input() {
        let lexer = Lexer::new("ab<red>cd<bold>ef</red>gh</bold>ij<green>kl</>mn");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("ab"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("cd"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("ef"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("gh"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("ij"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("green"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("kl"))));
        // TODO: fix this tag closer if StyleCloser holds an Option
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser(""))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("mn"))));
        assert_eq!(parser.next(), None);
    }
}
