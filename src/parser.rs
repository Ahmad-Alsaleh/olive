// TODO: remove me
#![allow(dead_code)]

use crate::lex::Token;
use colored::{Color, Styles};
use std::{iter::Peekable, str::FromStr};

#[derive(Debug, PartialEq)]
pub(crate) enum Node<'a> {
    Text(&'a str),
    // TODO: replace styleopen/closer with Tag(enum Tag{Color, Styles})
    // where Color and Styles are from the color crate
    TagOpener(Tag),
    TagCloser(Option<Tag>), // using `Option` as we can have `</>` as a tag closer
}

#[derive(Debug, PartialEq)]
pub(crate) enum Tag {
    Color(Color),
    Styles(Styles),
}

impl TryFrom<&str> for Tag {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // TODO: support having a color and a style in the same tag text, e.g.: <red bold>, <bold
        // red>, <red bold on blue>. an easy way to implement it is to split on whitespace and
        // make two-word colors (eg light-blue) one word seperated by a dash.
        // TODO: parse background color (syntax: <on red>, <green on blue>, <rgb(1,2,3) on yello>)
        // an easy way to implement it is to split at 'on', anything before it, if any, is fg and
        // anything after it, if any, is bg. so over all, split once at 'on' then split the first
        // part at white space (for color + styles).
        // TODO: add test cases for rgb parsing
        fn parse_rgb_color(s: &str) -> Result<Color, ()> {
            let Some(bracket_i) = s.find(')') else {
                return Err(());
            };
            let mut color = s[4..bracket_i].splitn(3, ',');
            // `extra` is used to ensure exactly three values are given (r, g, and b only)
            let (r, g, b, extra) = (color.next(), color.next(), color.next(), color.next());
            match (r, g, b, extra) {
                (Some(r), Some(g), Some(b), None) => Ok(Color::TrueColor {
                    r: r.trim().parse().map_err(|_| ())?,
                    g: g.trim().parse().map_err(|_| ())?,
                    b: b.trim().parse().map_err(|_| ())?,
                }),
                // TODO: use better errors
                _ => Err(()),
            }
        }
        if value.starts_with("rgb(") {
            let color = parse_rgb_color(value)?;
            Ok(Tag::Color(color))
        }
        // TODO: replace `Color::from_str` as it allocates,
        // plus, colors like `light blue` should be `light-blue`
        else if let Ok(color) = Color::from_str(value) {
            Ok(Tag::Color(color))
        } else if value.eq_ignore_ascii_case("bold") || value.eq_ignore_ascii_case("b") {
            Ok(Tag::Styles(Styles::Bold))
        } else if value.eq_ignore_ascii_case("dimmed") {
            Ok(Tag::Styles(Styles::Dimmed))
        } else if value.eq_ignore_ascii_case("underline") || value.eq_ignore_ascii_case("u") {
            Ok(Tag::Styles(Styles::Underline))
        } else if value.eq_ignore_ascii_case("reversed") {
            Ok(Tag::Styles(Styles::Reversed))
        } else if value.eq_ignore_ascii_case("italic") || value.eq_ignore_ascii_case("i") {
            Ok(Tag::Styles(Styles::Italic))
        } else if value.eq_ignore_ascii_case("blink") {
            Ok(Tag::Styles(Styles::Blink))
        } else if value.eq_ignore_ascii_case("hidden") {
            Ok(Tag::Styles(Styles::Hidden))
        } else if value.eq_ignore_ascii_case("strikethrough") || value.eq_ignore_ascii_case("s") {
            Ok(Tag::Styles(Styles::Strikethrough))
        } else {
            Err(())
        }
    }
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
                    (Some(Token::Text(tag_text)), Some(Token::GreaterThan)) => {
                        if let Ok(tag) = Tag::try_from(tag_text) {
                            Some(Ok(Node::TagOpener(tag)))
                        } else {
                            Some(Err(()))
                        }
                    }
                    // TODO: we can give more specific errors here (eg the exact cause)
                    _ => Some(Err(())),
                }
            }
            Token::GreaterThan => Some(Err(())),
            Token::SlashedLessThan => {
                let (a, b) = (self.tokens.next(), self.tokens.peek());
                match (a, b) {
                    (Some(Token::Text(tag_text)), Some(Token::GreaterThan)) => {
                        self.tokens.next(); // consume the `>` token since we only peek-ed it
                        if let Ok(tag) = Tag::try_from(tag_text) {
                            Some(Ok(Node::TagCloser(Some(tag))))
                        } else {
                            Some(Err(()))
                        }
                    }
                    (Some(Token::GreaterThan), _) => Some(Ok(Node::TagCloser(None))),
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
        assert_eq!(parser.next(), Some(Ok(Node::TagCloser(None))));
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
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagOpener(Tag::Color(Color::Red))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagCloser(Some(Tag::Color(Color::Red)))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("red"))));
        assert_eq!(parser.next(), None);

        let lexer = Lexer::new("bold<bold>bold</bold>bold");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagOpener(Tag::Styles(Styles::Bold))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagCloser(Some(Tag::Styles(Styles::Bold)))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("bold"))));
        assert_eq!(parser.next(), None);
    }

    #[test]
    fn a_long_input() {
        let lexer = Lexer::new("ab<red>cd<bold>ef</red>gh</bold>ij<green>kl</>mn");
        let mut parser = Parser::new(lexer);
        assert_eq!(parser.next(), Some(Ok(Node::Text("ab"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagOpener(Tag::Color(Color::Red))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("cd"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagOpener(Tag::Styles(Styles::Bold))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("ef"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagCloser(Some(Tag::Color(Color::Red)))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("gh"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagCloser(Some(Tag::Styles(Styles::Bold)))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("ij"))));
        assert_eq!(
            parser.next(),
            Some(Ok(Node::TagOpener(Tag::Color(Color::Green))))
        );
        assert_eq!(parser.next(), Some(Ok(Node::Text("kl"))));
        // TODO: fix this tag closer if StyleCloser holds an Option
        assert_eq!(parser.next(), Some(Ok(Node::TagCloser(None))));
        assert_eq!(parser.next(), Some(Ok(Node::Text("mn"))));
        assert_eq!(parser.next(), None);
    }
}
