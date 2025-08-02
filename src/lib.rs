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
//! ```plain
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
//! ```plain
//!                               ----------------bold----------------
//!                               |                                  |
//! `"plain text<red>colored text<b>colored and bold</red>bold text</b>plain text"`
//!              |                  |              |    |
//!              |                  ------both------    |
//!              |                                      |
//!              ------------------red-------------------
//! ```
//!

// TODO: add rgb and hex and tag parsing like so
// let _x = "<rgb(125,16,17) tag(my-name)>hello</tag(my-tag)>";
// let _x = "<#A1B2C3>hello</>";

// TODO: find more lints that are good like this one
#![warn(missing_docs)]

use crate::{lex::Lexer, parser::Parser, styler::Styler};

mod lex;
mod parser;
mod styler;

// TODO:
// we can do many things here (maybe make one func per option and let the lib user decide)
// we can either do: styler.collect::<Vec<_>>() and print at once.
// or we can do: if styler.any(|x|x.is_err()) { panic! or return an error }
// or we can do: styler.for_each(|x| print!(x)); println!(); (but panic or return an error)
// or we can implement Write for `Styler` which will help us avoid allocating as we are writing
// directly to the buffer

pub fn pprint(s: &str) {
    let styler = Styler::new(Parser::new(Lexer::new(s)));
    styler.for_each(|x| print!("{}", x.unwrap()));
}

pub fn pprintln(s: &str) {
    pprint(s);
    println!();
}
