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
    NodeStream: Iterator<Item = Node<'a>>,
{
    nodes: NodeStream,
    styles: Vec<&'a str>,
}

impl<'a, NodeStream> Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Node<'a>>,
{
    /// Create a styler from an iterator that emits `Node`s, such as a `Parser`.
    fn new(nodes: NodeStream) -> Self {
        Self {
            nodes,
            styles: Vec::new(),
        }
    }
}

impl<'a, NodeStream> Iterator for Styler<'a, NodeStream>
where
    NodeStream: Iterator<Item = Node<'a>>,
{
    type Item = StyledText<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let node = self.nodes.next()?;
            match node {
                Node::StyleOpener(style) => {
                    self.styles.push(style);
                }
                Node::StyleCloser(style) => {
                    // remove all occurences of `style` in `self.styles`
                    while let Some(i) = self.styles.iter().position(|&item| item == style) {
                        self.styles.remove(i);
                    }
                }
                Node::Text(text) => {
                    return Some(StyledText {
                        text,
                        styles: self.styles.clone(),
                    });
                }
            }
        }
    }
}
