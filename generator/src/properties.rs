//! The four properties of the table that make every text read in one way, and
//! the simple units they allow.

use std::{
    borrow::Cow,
    collections::{BTreeMap, btree_map::Entry},
    ops::ControlFlow,
};

use crate::{
    essence::Essence,
    grammar::{Exponent, Semantics, Tokens, UnitParser},
};

/// The prefix and atom a simple unit is spelled with, as indices into the
/// table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spelling {
    pub prefix: Option<usize>,
    pub atom: usize,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Violation {
    #[error("two atoms are spelled `{symbol}`")]
    DuplicateAtom { symbol: String },
    #[error("`{symbol}` holds a digit outside its brackets")]
    Digit { symbol: String },
    #[error("`{symbol}` holds `{character}` outside its brackets")]
    Operator { symbol: String, character: char },
    #[error("`{symbol}` nests a bracket or leaves one open")]
    Bracket { symbol: String },
    #[error("`{symbol}` is not read as one symbol without exponent")]
    NotOneSymbol { symbol: String },
    #[error("`{prefix}` before the metric `{atom}` spells an atom")]
    PrefixedAtom { prefix: String, atom: String },
    #[error("`{symbol}` splits into a prefix and a metric atom in two ways")]
    TwoSplits { symbol: String },
}

const OPERATORS: [char; 10] = ['{', '}', '(', ')', '.', '/', '+', '-', '=', '"'];

/// Lists the simple units of the table, or every violation of the four
/// properties.
pub fn simple_units(essence: &Essence) -> Result<BTreeMap<Cow<'_, str>, Spelling>, Vec<Violation>> {
    let mut violations = Vec::new();
    let mut units = BTreeMap::new();
    for (index, atom) in essence.atoms.iter().enumerate() {
        match units.entry(Cow::Borrowed(atom.symbol.as_str())) {
            Entry::Vacant(vacant) => {
                vacant.insert(Spelling { prefix: None, atom: index });
            }
            Entry::Occupied(_) => {
                violations.push(Violation::DuplicateAtom { symbol: atom.symbol.clone() });
            }
        }
    }
    for (prefix_index, prefix) in essence.prefixes.iter().enumerate() {
        for (atom_index, atom) in essence.atoms.iter().enumerate().filter(|(_, atom)| atom.metric) {
            match units.entry(Cow::Owned(format!("{}{}", prefix.symbol, atom.symbol))) {
                Entry::Vacant(vacant) => {
                    vacant.insert(Spelling { prefix: Some(prefix_index), atom: atom_index });
                }
                Entry::Occupied(occupied) => {
                    violations.push(match occupied.get().prefix {
                        None => {
                            Violation::PrefixedAtom {
                                prefix: prefix.symbol.clone(),
                                atom: atom.symbol.clone(),
                            }
                        }
                        Some(_) => Violation::TwoSplits { symbol: occupied.key().to_string() },
                    });
                }
            }
        }
    }
    let parser = UnitParser::new();
    for symbol in units.keys() {
        if let ControlFlow::Break(violation) = characters(symbol) {
            violations.push(violation);
        }
        if parser.parse(&Recorder, Tokens::new(symbol)).ok().flatten().as_deref()
            != Some(symbol.as_ref())
        {
            violations.push(Violation::NotOneSymbol { symbol: symbol.to_string() });
        }
    }
    if violations.is_empty() { Ok(units) } else { Err(violations) }
}

/// Checks the first two properties on the characters of one simple unit.
fn characters(symbol: &str) -> ControlFlow<Violation> {
    let owned = || symbol.to_owned();
    let leading_digits = if symbol.starts_with("10*") || symbol.starts_with("10^") { 2 } else { 0 };
    let mut inside = false;
    for (position, character) in symbol.chars().enumerate() {
        match (inside, character) {
            (false, '[') => inside = true,
            (true, ']') => inside = false,
            (true, '[') | (false, ']') => {
                return ControlFlow::Break(Violation::Bracket { symbol: owned() });
            }
            (false, digit) if digit.is_ascii_digit() && position >= leading_digits => {
                return ControlFlow::Break(Violation::Digit { symbol: owned() });
            }
            (false, operator) if OPERATORS.contains(&operator) => {
                return ControlFlow::Break(Violation::Operator {
                    symbol: owned(),
                    character: operator,
                });
            }
            _ => {}
        }
    }
    if inside {
        return ControlFlow::Break(Violation::Bracket { symbol: owned() });
    }
    ControlFlow::Continue(())
}

/// Reads a text to the one symbol it holds, if it holds nothing else.
struct Recorder;

impl Semantics for Recorder {
    type Value = Option<String>;
    type Error = ();

    fn simple(&self, symbol: &str, exponent: Option<Exponent<'_>>) -> Result<Self::Value, ()> {
        Ok(exponent.is_none().then(|| symbol.to_owned()))
    }

    fn factor(&self, _digits: &str) -> Result<Self::Value, ()> {
        Ok(None)
    }

    fn unity(&self) -> Self::Value {
        None
    }

    fn parenthesized(&self, _term: Self::Value) -> Result<Self::Value, ()> {
        Ok(None)
    }

    fn invert(&self, _value: Self::Value) -> Result<Self::Value, ()> {
        Ok(None)
    }

    fn multiply(&self, _left: Self::Value, _right: Self::Value) -> Result<Self::Value, ()> {
        Ok(None)
    }

    fn divide(&self, _left: Self::Value, _right: Self::Value) -> Result<Self::Value, ()> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::{Spelling, Violation, simple_units};
    use crate::essence::{read, sample};

    fn unit(symbol: &str, metric: bool) -> String {
        let symbol = symbol.replace('"', "&quot;");
        let metric = if metric { "yes" } else { "no" };
        format!(r#"<unit Code="{symbol}" isMetric="{metric}"><value Unit="1" value="1"/></unit>"#)
    }

    fn violations(prefixes: &[&str], units: &[(&str, bool)]) -> Vec<Violation> {
        let prefixes: String = prefixes
            .iter()
            .map(|symbol| format!(r#"<prefix Code="{symbol}"><value value="1e3"/></prefix>"#))
            .collect::<Vec<_>>()
            .concat();
        let units: String = units.iter().map(|(symbol, metric)| unit(symbol, *metric)).collect();
        simple_units(&read(&sample(&prefixes, &units)).unwrap()).err().unwrap_or_default()
    }

    #[test]
    fn prefixes_multiply_the_metric_atoms() {
        let essence = read(&sample(
            r#"<prefix Code="k"><value value="1e3"/></prefix>"#,
            &(unit("L", true) + &unit("[in_i]", false) + &unit("10*", false)),
        ))
        .unwrap();
        let units = simple_units(&essence).unwrap();
        assert_eq!(units.len(), 10 + 8);
        assert_eq!(units["kL"], Spelling { prefix: Some(0), atom: 7 });
        assert_eq!(units["10*"], Spelling { prefix: None, atom: 9 });
        assert!(!units.contains_key("k[in_i]"));
    }

    #[test]
    fn digits_stand_only_in_the_leading_ten_of_a_power_of_ten() {
        assert_eq!(violations(&[], &[("10*", false), ("10^", false), ("[a2]", false)]), []);
        assert_eq!(violations(&[], &[("1m", false)]), [Violation::Digit { symbol: "1m".into() }]);
        assert_eq!(violations(&[], &[("10x", false)]), [Violation::Digit { symbol: "10x".into() }]);
        assert_eq!(
            violations(&[], &[("m[a]2", false)]),
            [
                Violation::Digit { symbol: "m[a]2".into() },
                Violation::NotOneSymbol { symbol: "m[a]2".into() }
            ]
        );
    }

    #[test]
    fn operators_stand_only_inside_brackets() {
        assert_eq!(violations(&[], &[("[m/s.(x)]", false)]), []);
        for operator in ['{', '}', '(', ')', '.', '/', '+', '-', '=', '"'] {
            let symbol = format!("a{operator}b");
            assert_eq!(
                violations(&[], &[(&symbol, false)]).first(),
                Some(&Violation::Operator { symbol: symbol.clone(), character: operator })
            );
        }
    }

    #[test]
    fn brackets_neither_nest_nor_stay_open() {
        for symbol in ["[a[b]]", "a]", "[a"] {
            assert_eq!(
                violations(&[], &[(symbol, false)]).first(),
                Some(&Violation::Bracket { symbol: symbol.into() })
            );
        }
    }

    #[test]
    fn a_character_the_lexer_does_not_read_is_found() {
        assert_eq!(
            violations(&[], &[("a b", false)]),
            [Violation::NotOneSymbol { symbol: "a b".into() }]
        );
    }

    #[test]
    fn a_prefixed_metric_atom_spelling_an_atom_is_found() {
        assert_eq!(
            violations(&["x"], &[("d", true), ("xd", false)]),
            [Violation::PrefixedAtom { prefix: "x".into(), atom: "d".into() }]
        );
        assert_eq!(violations(&["x"], &[("d", false), ("xd", false)]), []);
    }

    #[test]
    fn a_text_with_two_splits_is_found() {
        assert_eq!(
            violations(&["d", "da"], &[("aL", true), ("L", true)]),
            [Violation::TwoSplits { symbol: "daL".into() }]
        );
    }

    #[test]
    fn a_repeated_atom_is_found() {
        assert_eq!(
            violations(&[], &[("L", false), ("L", false)]),
            [Violation::DuplicateAtom { symbol: "L".into() }]
        );
    }

    #[test]
    fn the_table_of_ucum_has_the_four_properties() {
        let essence = read(include_str!("../../ucum/ucum-essence.xml")).unwrap();
        let units = simple_units(&essence).unwrap();
        assert_eq!(units.len(), 2616);
        assert_eq!(units.values().filter(|spelling| spelling.prefix.is_none()).count(), 312);
    }
}
