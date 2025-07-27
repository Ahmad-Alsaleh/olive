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

mod lex;
mod parser;
mod styler;
