// TODO: remove me
#![allow(dead_code)]

use crate::parser::{Node, Tag};
use colored::{ColoredString, Style};
use std::collections::VecDeque;

pub(crate) struct Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    nodes: NodeStream,
    current_tags: VecDeque<Tag>, // `VecDeque` is used as coppies at most n/2 values when removing
                                 // an item, compared to a `Vec` which removes at most n values.
}

impl<'a, NodeStream> Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    /// Create a styler from an iterator that emits `Node`s, such as a `Parser`.
    pub(crate) fn new(nodes: NodeStream) -> Self {
        Self {
            nodes,
            current_tags: VecDeque::new(),
        }
    }
}

impl<'a, NodeStream> Iterator for Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    // TODO: use better errors that are useful for the lib client to debug
    // TODO repalce ColoredString with ColoredStr to avoid allocations. Todo that,
    // create a struct ColoredStr that implements Display.
    type Item = Result<ColoredString, ()>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let node = self.nodes.next()?;
            match node {
                Err(()) => return Some(Err(())),
                Ok(Node::TagOpener(tag)) => self.current_tags.push_back(tag),
                Ok(Node::TagCloser(None)) => {
                    self.current_tags.pop_back();
                }
                Ok(Node::TagCloser(Some(tag))) => {
                    if let Some(i) = self.current_tags.iter().rposition(|item| *item == tag) {
                        // remove the last pushed matching tag
                        self.current_tags.remove(i);
                    } else {
                        // closing a non-opened tag. e.g.: "hello</green>"
                        return Some(Err(()));
                    }
                }
                Ok(Node::Text(text)) => {
                    let mut colored_string = ColoredString::from(text);

                    // TODO: consider caching the index of the last pushed color/styles
                    // instead of searching for it everytime. but make sure to update
                    // this index whenever we push/remove from the vec, and make sure
                    // to correctly handle both cases when removing and item that is
                    // and isn't at the cached index

                    let fg_color = self.current_tags.iter().rev().find_map(|tag| {
                        if let Tag::Color(color) = tag {
                            Some(*color)
                        } else {
                            None
                        }
                    });
                    colored_string.fgcolor = fg_color;

                    let styles = self.current_tags.iter().filter_map(|tag| {
                        if let Tag::Styles(styles) = tag {
                            Some(*styles)
                        } else {
                            None
                        }
                    });
                    colored_string.style = Style::from_iter(styles);
                    return Some(Ok(colored_string));
                }
            }
        }
    }
}

// TODO: fix the tests here
#[cfg(test)]
mod tests {
    use colored::{Color, Style};

    macro_rules! styler {
        ($input:expr) => {{
            use crate::{lex::Lexer, parser::Parser, styler::Styler};
            Styler::new(Parser::new(Lexer::new($input)))
        }};
    }

    // macro_rules! check_next_style {
    //     ($styler:ident, None) => {
    //         assert_eq!($styler.next(), None);
    //     };
    //     ($styler:ident, $text:literal) => {
    //         assert_eq!(
    //             $styler.next(),
    //             Some(Ok(StyledText {
    //                 text: $text,
    //                 styles: vec![],
    //             }))
    //         );
    //     };
    //     ($styler:ident, $text:literal, $($styles:literal),*) => {
    //         assert_eq!(
    //             $styler.next(),
    //             Some(Ok(StyledText {
    //                 text: $text,
    //                 styles: vec![$($styles),*],
    //             }))
    //         );
    //     };
    // }

    #[test]
    fn tag_not_closed() -> Result<(), ()> {
        let input = "<red>some text";
        let mut styler = styler!(input);
        let text = styler.next().ok_or(())??;
        dbg!(&text);
        println!("{text}");
        assert_eq!(text.input, "some text");
        assert_eq!(text.fgcolor, Some(Color::Red));
        assert_eq!(text.bgcolor, None);
        assert_eq!(text.style, Style::default());
        Ok(())
    }

    //     match styler.next() {
    //         Some(Ok(ColoredString {
    //             input,
    //             fgcolor,
    //             bgcolor,
    //             style,
    //             ..
    //         })) if input == "some text"
    //             && fgcolor == Some(Color::Red)
    //             && bgcolor.is_none()
    //             && style == Style::default() =>
    //         {
    //             Ok(())
    //         }
    //         _ => Err(()),
    //     };
    //
    //     assert_eq!(
    //         styler.next(),
    //         Some(Ok(ColoredString {
    //             input: "some text".into(),
    //             fgcolor: None,
    //             bgcolor: None,
    //             style: Style::default(),
    //         }))
    //     );
    //     check_next_style!(styler, "some text", "red");
    //     check_next_style!(styler, None);
    //
    //     let input = "hello<red>some text";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, "hello",);
    //     check_next_style!(styler, "some text", "red");
    //     check_next_style!(styler, None);
    // }
    //
    // #[test]
    // fn styled_text_and_plain_text() {
    //     let input = "not tagged<red>tagged text</red>not tagged again";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, "not tagged",);
    //     check_next_style!(styler, "tagged text", "red");
    //     check_next_style!(styler, "not tagged again",);
    //     check_next_style!(styler, None);
    // }
    //
    // #[test]
    // fn allinput_is_colored_and_styled() {
    //     let input = "<red><bold>some text</bold></red>";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, "some text", "red", "bold");
    //     check_next_style!(styler, None);
    //
    //     let input = "<bold><red>some text</red></bold>";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, "some text", "bold", "red");
    //     check_next_style!(styler, None);
    // }
    //
    // #[test]
    // fn nothing_to_style() {
    //     let input = "<red></red>";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, None);
    //
    //     let input = "<red></>";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, None);
    //
    //     let input = "<red></bold></></>";
    //     let mut styler = styler!(input);
    //     check_next_style!(styler, None);
    // }
    //
    // #[test]
    // fn no_style() {
    //     let input = "hello";
    // }
    //
    // #[test]
    // fn interleaving_colors_and_styles() {
    //     let input = "plain text<bold>bold text<red>red and bold</bold>red again</red>plain again";
    //     let input = "plain text<red>red text<bold>red and bold</red>bold again</bold>plain again";
    // }
    //
    // #[test]
    // fn overloapping_colors_and_styles() {
    //     let input = "plain text<red>red text<bold>bold text</bold>red again</red>plain again";
    // }
    //
    // #[test]
    // fn overloapping_colros() {
    //     let input = "plain text<red>red text<green>green text</green>red again</red>plain again";
    // }
    //
    // #[test]
    // fn interleaving_colors() {
    //     let input = "plain text<red>red text<green>green text</red>green again</green>plain again";
    // }
    //
    // #[test]
    // fn invalid_tag_name() {
    //     let input = "<invalid>some text</invalid>";
    // }
}
