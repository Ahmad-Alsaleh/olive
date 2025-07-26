//! This library is split into three main parts: a `Lexer`, a `Parser`, and a `Styler`.
//! The `Lexer`, splits the input string into small units called `Token`s. Then, those tokens are
//! forwarded to the `Parser` which groups the `Token`s from the previous step into bigger parts
//! called `Node`s. Then, those `Node`s are passed to the `Styler` which strips out the styling
//! tags (e.g. `<red>`) and applies the nessecary styles to the text in the original string.
//!
//! Consider the following string: `"<red>hello</red>"`.
//!
//! First, the `Lexer` will emit the following `Token`s:
//! `< | red | > | hello | </ | red | >`
//!
//! Then, the `Parser` will emit the following `Node`s:
//! `<red> | hello | </red>`
//! Notice how `<red>` is one group now (same for `</red>`).
//!
//! Then, the styler will decide what style(s) each text part will have:
//! ```
//! <red> | hello | </red>
//!         ^^^^^
//!         red
//! ```
//!
//! This architecture is particularly useful for:
//! - Error handeling, for example if a tag wasn't closed properly.
//! - Interleaving stylers, see the example below.
//!
//! Also, this architecture is pretty fast since the string is scanned exactly once.
//! Additionally, the number of allocations is minimized and references to the original string
//! are used almost always. Lastly, all `Token`s and `Node`s are lazly generated, which avoids
//! doing unneeded work in case of errors.
//!
//! Notice how the part in the middle is both colored and in bold, this is because the stylers are
//! Interleaving.
//!
//!                               ----------------bold----------------
//!                               |                                  |
//! `"plain text<red>colored text<b>colored and bold</red>bold text</b>plain text"`
//!              |                  |              |    |
//!              |                  ------both------    |
//!              |                                      |
//!              ------------------red-------------------
//!
//!
//!

mod lex;
mod parser;
mod styler;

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
