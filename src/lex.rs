// TODO: remove me
#![allow(dead_code)]

#[derive(Debug, PartialEq)]
pub(crate) enum Token<'a> {
    LessThan,
    GreaterThan,
    SlashedLessThan,
    Text(&'a str),
}

// TODO: remove `plain` and make this doc-test compile
/// A struct that implements an iterator that emit `Token`s. For example, `"<red>hello</red>` will
/// be lexed into the tokens `< | red | > | hello | </ | red | >`.
///
/// See the `crate` level documentation for more information.
///
/// # Examples
///
/// ```plain
/// # use olive::lex::{Lexer, Token};
/// let mut lexer = Lexer::new("<red>some text</red>");
/// assert_eq!(lexer.next(), Some(Token::LessThan));
/// assert_eq!(lexer.next(), Some(Token::Text("red")));
/// assert_eq!(lexer.next(), Some(Token::GreaterThan));
/// assert_eq!(lexer.next(), Some(Token::Text("some text")));
/// assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
/// assert_eq!(lexer.next(), Some(Token::Text("red")));
/// assert_eq!(lexer.next(), Some(Token::GreaterThan));
/// assert_eq!(lexer.next(), None);
/// ```
pub(crate) struct Lexer<'a> {
    rest: &'a str,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self { rest: input }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.starts_with("</") {
            self.rest = &self.rest[2..];
            return Some(Token::SlashedLessThan);
        }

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

                // search for a bracket that is not escaped, i.e. not followed by another bracket
                // such as `>>` or `<<`
                loop {
                    let Some(i) = self.rest[bracket_i..].find(['<', '>']) else {
                        bracket_i = self.rest.len();
                        break;
                    };

                    bracket_i += i;

                    let mut bracket_onwards = self.rest[bracket_i..].chars();
                    let (bracket, next_char) = (bracket_onwards.next(), bracket_onwards.next());
                    if next_char != bracket {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_tags() {
        let mut lexer = Lexer::new("some text");
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn escape() {
        let mut lexer = Lexer::new("123<<456");
        assert_eq!(lexer.next(), Some(Token::Text("123<<456")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("456>>123");
        assert_eq!(lexer.next(), Some(Token::Text("456>>123")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn braket_only() {
        let mut lexer = Lexer::new(">");
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("<");
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn escaped_braket_only() {
        let mut lexer = Lexer::new(">>");
        assert_eq!(lexer.next(), Some(Token::Text(">>")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("<<");
        assert_eq!(lexer.next(), Some(Token::Text("<<")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn start_braket() {
        let mut lexer = Lexer::new(">some text");
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("<some text");
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn start_escaped_braket() {
        let mut lexer = Lexer::new(">>some text");
        assert_eq!(lexer.next(), Some(Token::Text(">>some text")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("<<some text");
        assert_eq!(lexer.next(), Some(Token::Text("<<some text")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn end_braket() {
        let mut lexer = Lexer::new("some text>");
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("some text<");
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn end_escaped_braket() {
        let mut lexer = Lexer::new("some text>>");
        assert_eq!(lexer.next(), Some(Token::Text("some text>>")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("some text<<");
        assert_eq!(lexer.next(), Some(Token::Text("some text<<")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn all_input_is_tagged() {
        let mut lexer = Lexer::new("<red>some text</red>");
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("red")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("some text")));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::Text("red")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn slashed_less_than() {
        let mut lexer = Lexer::new("abc</def");
        assert_eq!(lexer.next(), Some(Token::Text("abc")));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::Text("def")));
        assert_eq!(lexer.next(), None);

        let mut lexer = Lexer::new("abc<</def");
        assert_eq!(lexer.next(), Some(Token::Text("abc<</def")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn empty_input() {
        let mut lexer = Lexer::new("");
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn a_long_input() {
        let mut lexer = Lexer::new("ab<cd>ef<gh>ij</kl>mn</op>qr<<st<</uv>>wx");

        assert_eq!(lexer.next(), Some(Token::Text("ab")));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("cd")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("ef")));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("gh")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("ij")));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::Text("kl")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("mn")));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::Text("op")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("qr<<st<</uv>>wx")));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn greater_than_then_less_than() {
        let mut lexer = Lexer::new("<red><blue>hello</></>");
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("red")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::Text("blue")));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::Text("hello")));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn greater_than_then_less_than_without_text_before_it() {
        let mut lexer = Lexer::new("><");
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn less_than_then_greater_than() {
        let mut lexer = Lexer::new("hello<>");
        assert_eq!(lexer.next(), Some(Token::Text("hello")));
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);
    }

    #[test]
    fn less_than_then_greater_than_without_text_before_it() {
        let mut lexer = Lexer::new("<>");
        assert_eq!(lexer.next(), Some(Token::LessThan));
        assert_eq!(lexer.next(), Some(Token::GreaterThan));
        assert_eq!(lexer.next(), None);
    }
}
