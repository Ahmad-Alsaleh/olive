#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    LessThan,
    GreaterThan,
    SlashedLessThan,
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
                loop {
                    let Some(i) = self.rest[bracket_i..].find(['<', '>']) else {
                        bracket_i = self.rest.len();
                        break;
                    };

                    bracket_i += i;

                    if !self.rest[bracket_i + 1..].starts_with(['<', '>']) {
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
}

// #[test]
// fn tag_not_closed() {
//     let mut lexer = Lexer::new("<red>some text");
//     assert_eq!(lexer.next(), Some(Token::LessThan));
//     assert_eq!(lexer.next(), Some(Token::Text("red")));
//     assert_eq!(lexer.next(), Some(Token::GreaterThan));
//     assert_eq!(lexer.next(), Some(Token::Text("some text")));
//     assert_eq!(lexer.next(), None);
// }
//
// #[test]
// fn tag_not_opened() {
//     let mut lexer = Lexer::new("some text</red>");
//     assert_eq!(lexer.next(), Some(Token::Text("some text")));
//     assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
//     assert_eq!(lexer.next(), Some(Token::Text("red")));
//     assert_eq!(lexer.next(), Some(Token::GreaterThan));
//     assert_eq!(lexer.next(), None);
// }
//
// #[test]
// fn inner_text_is_tagged() {
//     let mut lexer = Lexer::new("not tagged<red>tagged text</red>not tagged again");
//     assert_eq!(lexer.next(), Some(Token::Text("not tagged")));
//
//     assert_eq!(lexer.next(), Some(Token::LessThan));
//     assert_eq!(lexer.next(), Some(Token::Text("red")));
//     assert_eq!(lexer.next(), Some(Token::GreaterThan));
//
//     assert_eq!(lexer.next(), Some(Token::Text("tagged text")));
//
//     assert_eq!(lexer.next(), Some(Token::SlashedLessThan));
//     assert_eq!(lexer.next(), Some(Token::Text("red")));
//     assert_eq!(lexer.next(), Some(Token::GreaterThan));
//
//     assert_eq!(lexer.next(), Some(Token::Text("not tagged again")));
//
//     assert_eq!(lexer.next(), None);
// }
//
//     #[test]
//     fn all_input_is_colored_and_styled() {
//         let mut lexer = Lexer::new("<red><bold>some text</bold></red>");
//         assert_eq!(lexer.next(), None);
//
//         let mut lexer = Lexer::new("<bold><red>some text</red></bold>");
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn unordered_tags_openners_and_closers() {
//         let mut lexer = Lexer::new("<red><bold>some text</red></bold>");
//         assert_eq!(lexer.next(), None);
//
//         let mut lexer = Lexer::new("<bold><red>some text</bold></red>");
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn tag_keyword_in_normal_text() {
//         let mut lexer = Lexer::new("red<red>red</red>red");
//         assert_eq!(lexer.next(), None);
//
//         let mut lexer = Lexer::new("bold<bold>bold</bold>bold");
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn overloapping_colors_and_styles() {
//         let mut lexer =
//             Lexer::new("plain text<red>red text<bold>bold text</bold>red again</red>plain again");
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn interleaving_colors_and_styles() {
//         let mut lexer = Lexer::new(
//             "plain text<bold>bold text<red>red and bold</bold>red again</red>plain again",
//         );
//         assert_eq!(lexer.next(), None);
//
//         let mut lexer = Lexer::new(
//             "plain text<red>red text<bold>red and bold</red>bold again</bold>plain again",
//         );
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn overloapping_colros() {
//         let mut lexer = Lexer::new(
//             "plain text<red>red text<green>green text</green>red again</red>plain again",
//         );
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn interleaving_colors() {
//         let mut lexer = Lexer::new(
//             "plain text<red>red text<green>green text</red>green again</green>plain again",
//         );
//         assert_eq!(lexer.next(), None);
//     }
//
//     #[test]
//     fn invalid_tag_name() {
//         let mut lexer = Lexer::new("<red>some text</red>");
//         assert_eq!(lexer.next(), None);
//     }
// }
