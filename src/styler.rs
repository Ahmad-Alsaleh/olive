// TODO: remove me
#![allow(dead_code)]

use crate::parser::Node;

// replace this type with a type from a lib
// use a lib with as little dependencies as possible,
// something very low level maybe
pub(crate) struct StyledText<'a> {
    text: &'a str,
    styles: Vec<&'a str>,
}

// impl<'a> Display for StyledText<'a> {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{}{text}", );
//     }
// }

pub(crate) struct Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    nodes: NodeStream,
    styles: Vec<&'a str>,
}

impl<'a, NodeStream> Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    /// Create a styler from an iterator that emits `Node`s, such as a `Parser`.
    pub(crate) fn new(nodes: NodeStream) -> Self {
        Self {
            nodes,
            styles: Vec::new(),
        }
    }
}

impl<'a, NodeStream> Iterator for Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Result<Node<'a>, ()>>,
{
    // TODO: use better errors that are useful for the lib client to debug
    type Item = Result<StyledText<'a>, ()>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let node = self.nodes.next()?;
            match node {
                Err(()) => return Some(Err(())),
                Ok(Node::StyleOpener(style)) => {
                    self.styles.push(style);
                }
                Ok(Node::StyleCloser(style)) => {
                    if let Some(i) = self.styles.iter().rposition(|&item| item == style) {
                        self.styles.remove(i);
                    } else {
                        // closing a non-opened tag. e.g.: "hello</green>"
                        return Some(Err(()));
                    }
                }
                Ok(Node::Text(text)) => {
                    return Some(Ok(StyledText {
                        text,
                        styles: self.styles.clone(),
                    }));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tag_not_closed() {
        let _input = "<red>some text";
        let _input = "hello<red>some text";
    }

    #[test]
    fn styled_text_and_plain_text() {
        let _input = "not tagged<red>tagged text</red>not tagged again";
    }

    #[test]
    fn all_input_is_colored_and_styled() {
        let _input = "<red><bold>some text</bold></red>";
        let _input = "<bold><red>some text</red></bold>";
    }

    #[test]
    fn nothing_to_style() {
        let _input = "<red></red>";
        let _input = "<red></>";
        let _input = "<red></bold></></>";
    }

    #[test]
    fn no_style() {
        let _input = "hello";
    }

    #[test]
    fn interleaving_colors_and_styles() {
        let _input = "plain text<bold>bold text<red>red and bold</bold>red again</red>plain again";
        let _input = "plain text<red>red text<bold>red and bold</red>bold again</bold>plain again";
    }

    #[test]
    fn overloapping_colors_and_styles() {
        let _input = "plain text<red>red text<bold>bold text</bold>red again</red>plain again";
    }

    #[test]
    fn overloapping_colros() {
        let _input = "plain text<red>red text<green>green text</green>red again</red>plain again";
    }

    #[test]
    fn interleaving_colors() {
        let _input = "plain text<red>red text<green>green text</red>green again</green>plain again";
    }

    #[test]
    fn invalid_tag_name() {
        let _input = "<invalid>some text</invalid>";
    }
}
