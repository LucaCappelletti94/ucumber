//! Reads the tokens of a text with the automaton generated from the `match`
//! block of `grammar/ucum.lalrpop`.

#[rustfmt::skip]
#[path = "tokens.rs"]
pub(crate) mod tokens;

use tokens::{ACCEPTS, CLASSES, TRANSITIONS};

/// A terminal of the grammar, by its index in the `match` block, with its
/// text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token<'input>(pub(crate) u8, pub(crate) &'input str);

impl core::fmt::Display for Token<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.1)
    }
}

/// The index of a token at a byte that starts no terminal, which the parser
/// refuses as it refuses any token where the grammar expects another.
const UNREADABLE: u8 = u8::MAX;

/// The state that starts a token.
const START: u8 = 1;

/// The state from which no byte reaches a terminal.
const DEAD: u8 = 0;

/// The tokens of a text, each the longest terminal at its offset.
pub(crate) struct Tokens<'input> {
    text: &'input str,
    offset: usize,
}

impl<'input> Tokens<'input> {
    /// The tokens of `text`.
    pub(crate) const fn new(text: &'input str) -> Self {
        Self { text, offset: 0 }
    }
}

impl<'input> Iterator for Tokens<'input> {
    type Item = (usize, Token<'input>, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let start = self.offset;
        let rest = self.text.get(start..).filter(|rest| !rest.is_empty())?;
        let mut state = START;
        let mut longest = None;
        for (read, byte) in (1..).zip(rest.bytes()) {
            state = CLASSES
                .get(usize::from(byte))
                .and_then(|class| TRANSITIONS.get(usize::from(state))?.get(usize::from(*class)))
                .copied()
                .unwrap_or(DEAD);
            if state == DEAD {
                break;
            }
            if let Some(Some(index)) = ACCEPTS.get(usize::from(state)) {
                longest = Some((*index, read));
            }
        }
        let Some((index, length)) = longest else {
            self.offset = self.text.len();
            return Some((start, Token(UNREADABLE, ""), start));
        };
        let end = start.saturating_add(length);
        self.offset = end;
        Some((start, Token(index, rest.get(..length).unwrap_or_default()), end))
    }
}
