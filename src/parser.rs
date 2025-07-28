// TODO: remove me
#![allow(dead_code)]

use crate::lex::Token;
use std::iter::Peekable;

#[derive(Debug, PartialEq)]
pub(crate) enum Node<'a> {
    Text(&'a str),
    StyleOpener(&'a str),
    StyleCloser(&'a str),
}

// TODO: remove `plain` and make this doc-test compile
/// A struct that implements an iterator that emits `Node`s. A `Node` is a group of `Token`s. For
/// example, `"<red>hello</red>"` will be lexed into the `Token`s: `< | red | > | hello | </ | red | >`.
/// Then, the `Parser` will group the first three tokens into a single node `<red>` and the last three
/// tokens into a single node `</red>`, producing the nodes: `<red> | hello | </red>`
///
///
/// See the `crate` level documentation for more information.
///
/// # Examples
///
/// ```plain
/// # use olive::lex::{Lexer, Token};
/// # use olive::parser::Node;
/// let lexer = Lexer::new("<red>some text</red>");
/// let mut parser = Parser::new(lexer);
/// assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("red"))));
/// assert_eq!(parser.next(), Some(Ok(Node::Text("some text"))));
/// assert_eq!(parser.next(), Some(Ok(Node::StyleCloser("red"))));
/// ```
pub(crate) struct Parser<'a, TokenStream>
where
    TokenStream: Iterator<Item = Token<'a>>,
{
    tokens: Peekable<TokenStream>,
}

impl<'a, TokenStream> Parser<'a, TokenStream>
where
    TokenStream: Iterator<Item = Token<'a>>,
{
    /// Create a parser from an iterator that emits `Token`s, such as a `Lexer`.
    pub(crate) fn new(tokens: TokenStream) -> Self {
        Self {
            tokens: tokens.peekable(),
        }
    }
}

impl<'a, TokenStream> Iterator for Parser<'a, TokenStream>
where
    TokenStream: Iterator<Item = Token<'a>>,
{
    // TODO: use better errors that are useful for the lib client to debug
    type Item = Result<Node<'a>, ()>;

    /// Should not call `next()` again after an error was returned
    fn next(&mut self) -> Option<Self::Item> {
        let token = self.tokens.next()?;
        match token {
            Token::LessThan => {
                let (a, b) = (self.tokens.next(), self.tokens.next());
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
                let (a, b) = (self.tokens.next(), self.tokens.peek());
                match (a, b) {
                    (Some(Token::Text(style)), Some(Token::GreaterThan)) => {
                        self.tokens.next(); // consume the `>` in `b` since we only peeked it
                        Some(Ok(Node::StyleCloser(style)))
                    }
                    (Some(Token::GreaterThan), _) => Some(Ok(Node::StyleCloser(""))),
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
    use crate::lex::Lexer;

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
    fn tag_keyword_in_normal_text() {
        let lexer = Lexer::new("red<red>red</red>red");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser("red"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(parser.next(), None);

        let lexer = Lexer::new("bold<bold>bold</bold>bold");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleOpener("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::StyleCloser("bold"))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(parser.next(), None);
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
