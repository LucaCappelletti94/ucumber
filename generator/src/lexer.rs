//! Splits the `match` block off the grammar and writes it as a table-driven
//! lexer, which reads a text without building an automaton first.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt::Write as _,
};

use anyhow::{Context, bail, ensure};
use regex_automata::{
    Anchored, MatchKind,
    dfa::{Automaton, StartKind, dense},
    nfa::thompson,
    util::{primitives::StateID, start, syntax},
};

/// A grammar whose terminals come from the generated lexer.
pub struct Split {
    /// The grammar without its `match` block, declaring its terminals as
    /// tokens of `crate::grammar::Token`.
    pub grammar: String,
    /// The source of `src/tokens.rs`.
    pub tokens: String,
}

/// One entry of the `match` block.
struct Entry {
    /// The pattern, a regular expression.
    pattern: String,
    /// The terminal as the grammar writes it, or `None` for skipped text.
    terminal: Option<String>,
}

/// Splits the `match` block off a grammar.
pub fn split(grammar: &str) -> anyhow::Result<Split> {
    let (head, block) =
        grammar.split_once("\nmatch {").context("the grammar has no `match` block")?;
    let (body, tail) = block.split_once("\n}").context("the `match` block has no end")?;
    let entries = entries(body)?;
    let terminals: Vec<&str> =
        entries.iter().filter_map(|entry| entry.terminal.as_deref()).collect();
    let tokens = render(&automaton(&entries)?, &terminals)?;
    Ok(Split { grammar: declare(head, tail, &terminals)?, tokens })
}

/// Reads the entries of a `match` block.
fn entries(mut body: &str) -> anyhow::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    loop {
        body = body
            .trim_start_matches(|character: char| character.is_whitespace() || character == ',');
        if body.starts_with("//") {
            body = body.split_once('\n').map_or("", |(_, rest)| rest);
            continue;
        }
        if body.is_empty() {
            return Ok(entries);
        }
        let (quoted, regular) = body.strip_prefix('r').map_or((body, false), |raw| (raw, true));
        let (literal, after) = quoted
            .strip_prefix('"')
            .and_then(|text| text.split_once('"'))
            .with_context(|| format!("an unreadable entry in the `match` block at `{body}`"))?;
        ensure!(regular || !literal.contains('\\'), "an escape in the literal `{literal}`");
        body = after.trim_start();
        let terminal = match body.strip_prefix("=>").map(str::trim_start) {
            Some(target) => {
                if let Some(skip) = target.strip_prefix('{') {
                    body = skip
                        .trim_start()
                        .strip_prefix('}')
                        .context("a skip block that is not empty")?;
                    None
                } else {
                    let length = target
                        .find(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '_'
                        })
                        .unwrap_or(target.len());
                    let (name, rest) =
                        target.split_at_checked(length).context("an unreadable name")?;
                    ensure!(!name.is_empty(), "the entry `{literal}` is renamed to nothing");
                    body = rest;
                    Some(name.to_owned())
                }
            }
            None if regular => bail!("the regular expression `{literal}` has no terminal name"),
            None => Some(format!("\"{literal}\"")),
        };
        let pattern = if regular { literal.to_owned() } else { regex_syntax::escape(literal) };
        entries.push(Entry { pattern, terminal });
    }
}

/// Declares the terminals of a grammar as the tokens of the generated lexer.
fn declare(head: &str, tail: &str, terminals: &[&str]) -> anyhow::Result<String> {
    let (preamble, parameters) =
        head.split_once("\ngrammar<").context("the grammar declares no type parameters")?;
    let grammar = format!("{parameters}{tail}");
    let (declaration, external) =
        grammar.split_once("\nextern {\n").context("the grammar has no `extern` block")?;
    let (types, rules) = external.split_once("\n}").context("the `extern` block has no end")?;
    let mut declared = format!(
        "{preamble}\nuse crate::grammar::{{Token, tokens}};\n\ngrammar<'input, {declaration}\nextern \
         {{\n    type Location = usize;\n{types}\n    enum Token<'input> {{\n"
    );
    for (index, terminal) in terminals.iter().enumerate() {
        let text = if terminal.starts_with('"') { "_" } else { "<&'input str>" };
        writeln!(declared, "        {terminal} => Token(tokens::TERMINAL_{index}, {text}),")?;
    }
    write!(declared, "    }}\n}}{rules}")?;
    Ok(declared)
}

/// The automaton that reads the longest token at an offset, its state 0
/// reading nothing more and its state 1 starting a token.
struct Lexer {
    /// The state after each state reads each byte.
    rows: Vec<Vec<usize>>,
    /// The terminal that ends at each state.
    accepts: Vec<Option<u8>>,
}

/// Builds the automaton of the entries of a `match` block.
fn automaton(entries: &[Entry]) -> anyhow::Result<Lexer> {
    let patterns: Vec<&str> = entries.iter().map(|entry| entry.pattern.as_str()).collect();
    let dfa = dense::Builder::new()
        .configure(
            dense::Config::new()
                .match_kind(MatchKind::All)
                .start_kind(StartKind::Anchored)
                .minimize(true),
        )
        .syntax(syntax::Config::new().unicode(false).utf8(false))
        .thompson(thompson::Config::new().utf8(false))
        .build_many(&patterns)
        .context("building the automaton of the `match` block")?;
    let mut indices = Vec::with_capacity(entries.len());
    let mut count = 0_u8;
    for entry in entries {
        indices.push(entry.terminal.as_ref().map(|_| count));
        if entry.terminal.is_some() {
            count =
                count.checked_add(1).context("the `match` block has more than 255 terminals")?;
        }
    }
    let first = dfa.start_state(&start::Config::new().anchored(Anchored::Yes))?;
    let mut successors = BTreeMap::new();
    let mut accepts = BTreeMap::new();
    let mut pending = vec![first];
    while let Some(state) = pending.pop() {
        if successors.contains_key(&state) {
            continue;
        }
        let row: Vec<StateID> = (0..=u8::MAX).map(|byte| dfa.next_state(state, byte)).collect();
        pending.extend(row.iter().copied());
        successors.insert(state, row);
        let end = dfa.next_eoi_state(state);
        accepts.insert(
            state,
            if dfa.is_match_state(end) {
                ensure!(dfa.match_len(end) == 1, "two entries of the `match` block read one token");
                let entry = dfa.match_pattern(end, 0).as_usize();
                let pattern = patterns.get(entry).copied().unwrap_or_default();
                ensure!(state != first, "the entry `{pattern}` reads an empty token");
                let index = indices.get(entry).copied().flatten();
                ensure!(index.is_some(), "the skipped entry `{pattern}` reads a token");
                index
            } else {
                None
            },
        );
    }
    // A state reached after a token ends reports that token one byte late,
    // so the states that still lead to the end of a token are found here.
    let mut live: BTreeSet<StateID> =
        accepts.iter().filter(|(_, accept)| accept.is_some()).map(|(state, _)| *state).collect();
    loop {
        let known = live.len();
        for (state, row) in &successors {
            if row.iter().any(|successor| live.contains(successor)) {
                live.insert(*state);
            }
        }
        if live.len() == known {
            break;
        }
    }
    ensure!(live.contains(&first), "no entry of the `match` block reads a token");
    let mut numbers = BTreeMap::from([(first, 1)]);
    let mut queue = VecDeque::from([first]);
    let mut rows = vec![vec![0; 256]];
    let mut accepted = vec![None];
    while let Some(state) = queue.pop_front() {
        let mut row = Vec::with_capacity(256);
        for (byte, successor) in (0..=u8::MAX).zip(successors.get(&state).into_iter().flatten()) {
            if !live.contains(successor) {
                row.push(0);
                continue;
            }
            ensure!(
                byte.is_ascii(),
                "a token of the `match` block reads the byte {byte:#04x}, outside ASCII"
            );
            let next = numbers.len().saturating_add(1);
            row.push(*numbers.entry(*successor).or_insert_with(|| {
                queue.push_back(*successor);
                next
            }));
        }
        rows.push(row);
        accepted.push(accepts.get(&state).copied().flatten());
    }
    let (rows, accepts) = minimize(&rows, &accepted);
    ensure!(rows.len() <= 256, "the lexer has {} states, more than 256", rows.len());
    Ok(Lexer { rows, accepts })
}

/// Merges the states no text tells apart, keeping state 0 dead and state 1
/// the start.
fn minimize(rows: &[Vec<usize>], accepts: &[Option<u8>]) -> (Vec<Vec<usize>>, Vec<Option<u8>>) {
    let (mut blocks, mut count) = number(accepts.iter());
    loop {
        let signatures = rows.iter().zip(&blocks).map(|(row, block)| {
            let targets: Vec<usize> =
                row.iter().filter_map(|target| blocks.get(*target).copied()).collect();
            (*block, targets)
        });
        let (refined, refined_count) = number(signatures);
        blocks = refined;
        if refined_count == count {
            break;
        }
        count = refined_count;
    }
    let mut minimal = vec![None; count];
    for ((row, accept), block) in rows.iter().zip(accepts).zip(&blocks) {
        if let Some(slot @ None) = minimal.get_mut(*block) {
            let targets = row.iter().filter_map(|target| blocks.get(*target).copied()).collect();
            *slot = Some((targets, *accept));
        }
    }
    minimal.into_iter().flatten().unzip()
}

/// Numbers keys by their first appearance.
fn number<Key: Ord>(keys: impl Iterator<Item = Key>) -> (Vec<usize>, usize) {
    let mut seen = BTreeMap::new();
    let numbers = keys
        .map(|key| {
            let next = seen.len();
            *seen.entry(key).or_insert(next)
        })
        .collect();
    (numbers, seen.len())
}

/// Writes the rows of an automaton over classes of bytes no state tells
/// apart, with the index of every terminal.
fn render(automaton: &Lexer, terminals: &[&str]) -> anyhow::Result<String> {
    let Lexer { rows, accepts } = automaton;
    let mut columns = Vec::<Vec<usize>>::new();
    let mut classes = Vec::with_capacity(256);
    for byte in 0..256 {
        let column: Vec<usize> = rows.iter().filter_map(|row| row.get(byte).copied()).collect();
        classes.push(columns.iter().position(|known| *known == column).unwrap_or_else(|| {
            columns.push(column);
            columns.len().saturating_sub(1)
        }));
    }
    let mut source = String::from(
        "// Generated by `ucumber-generator parser` from the `match` block of\n\
         // `grammar/ucum.lalrpop`. State 0 reads nothing more and state 1 starts\n\
         // a token.\n\n",
    );
    for (index, terminal) in terminals.iter().enumerate() {
        writeln!(
            source,
            "/// The terminal `{terminal}`.\npub(crate) const TERMINAL_{index}: u8 = {index};\n"
        )?;
    }
    source.push_str("/// The class of every byte.\npub(super) const CLASSES: [u8; 256] = [\n");
    for line in classes.chunks(16) {
        source.push_str("   ");
        for class in line {
            write!(source, " {class},")?;
        }
        source.push('\n');
    }
    writeln!(
        source,
        "];\n\n/// The state after each state reads a byte of each class.\n\
         pub(super) const TRANSITIONS: [[u8; {}]; {}] = [",
        columns.len(),
        rows.len()
    )?;
    for state in 0..rows.len() {
        let targets: Vec<String> = columns
            .iter()
            .filter_map(|column| column.get(state).map(ToString::to_string))
            .collect();
        writeln!(source, "    [{}],", targets.join(", "))?;
    }
    writeln!(
        source,
        "];\n\n/// The terminal that ends at each state.\n\
         pub(super) const ACCEPTS: [Option<u8>; {}] = [",
        accepts.len()
    )?;
    for accept in accepts {
        match accept {
            Some(index) => writeln!(source, "    Some({index}),")?,
            None => source.push_str("    None,\n"),
        }
    }
    source.push_str("];\n");
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::{Lexer, automaton, entries, split};

    impl Lexer {
        /// The terminal and the length of the longest token starting `text`.
        fn longest(&self, text: &str) -> Option<(u8, usize)> {
            let mut state = 1;
            let mut longest = None;
            for (length, byte) in (1..).zip(text.bytes()) {
                state = self.rows[state][usize::from(byte)];
                if state == 0 {
                    break;
                }
                if let Some(terminal) = self.accepts[state] {
                    longest = Some((terminal, length));
                }
            }
            longest
        }
    }

    fn lexer(block: &str) -> anyhow::Result<Lexer> {
        automaton(&entries(block)?)
    }

    fn refusal(block: &str) -> String {
        lexer(block).err().map(|error| error.to_string()).unwrap_or_default()
    }

    #[test]
    fn the_longest_token_wins() {
        let lexer = lexer(
            r#"
            // Digits alone or before letters.
            r"[0-9]+" => NUMBER,
            r"[0-9]*[a-z]+" => WORD,
            r"[a&&b]" => { },
            ".",
            "..",
            "#,
        )
        .unwrap();
        assert_eq!(lexer.longest("12"), Some((0, 2)));
        assert_eq!(lexer.longest("12ab.c"), Some((1, 4)));
        assert_eq!(lexer.longest("..."), Some((3, 2)));
        assert_eq!(lexer.longest(".a"), Some((2, 1)));
        assert_eq!(lexer.longest("-1"), None);
    }

    #[test]
    fn states_no_text_tells_apart_are_one() {
        assert_eq!(lexer(r#"r"ab|cb" => WORD"#).unwrap().rows.len(), 4);
    }

    #[test]
    fn entries_the_lexer_cannot_tell_apart_are_refused() {
        assert!(refusal(r#"r"[a-z]+" => WORD, r"b" => B"#).contains("two entries"));
        assert!(refusal(r#"r"a*" => A"#).contains("empty token"));
        assert!(refusal(r#"r" " => { }, r"a" => A"#).contains("skipped entry"));
        assert!(refusal(r#"r"a\xFF" => A"#).contains("outside ASCII"));
        assert!(refusal(r#"r"a""#).contains("no terminal name"));
        assert!(refusal(r#""\n""#).contains("escape"));
    }

    #[test]
    fn the_grammar_declares_its_terminals_as_tokens() {
        let grammar = "use crate::grammar::Semantics;\n\ngrammar<S>(semantics: &S) where S: \
                       Semantics;\n\nextern {\n    type Error = S::Error;\n}\n\nmatch {\n    \
                       r\"[a-z]+\" => WORD,\n    \".\",\n}\n\npub Unit: () = WORD \".\" => ();\n";
        assert_eq!(
            split(grammar).unwrap().grammar,
            "use crate::grammar::Semantics;\n\nuse crate::grammar::{Token, tokens};\n\n\
             grammar<'input, S>(semantics: &S) where S: Semantics;\n\nextern {\n    type \
             Location = usize;\n    type Error = S::Error;\n    enum Token<'input> {\n        \
             WORD => Token(tokens::TERMINAL_0, <&'input str>),\n        \".\" => \
             Token(tokens::TERMINAL_1, _),\n    }\n}\n\n\npub Unit: () = WORD \".\" => ();\n"
        );
    }
}
