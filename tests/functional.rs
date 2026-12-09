//! The validation and conversion cases of the UCUM functional tests of
//! `FHIR/Ucum-java` at `f4ccc581f49b58945d47d601945731111ce7324a`, copied
//! unmodified into `tests/data/UcumFunctionalTests.xml` under the Eclipse
//! Public License 1.0 of `tests/data/EPL-1.0.txt`. The other sections name
//! canonical forms and display names, which the crate does not write.

use roxmltree::{Document, Node};
use ucumber::Unit;

const TESTS: &str = include_str!("data/UcumFunctionalTests.xml");

fn cases<'document>(
    document: &'document Document<'_>,
    section: &str,
) -> Vec<Node<'document, 'document>> {
    document
        .root_element()
        .children()
        .filter(|node| node.has_tag_name(section))
        .flat_map(|node| node.children().filter(|case| case.has_tag_name("case")))
        .collect()
}

/// Whether a result matches an outcome to the decimals the outcome writes.
fn matches(result: f64, outcome: &str) -> bool {
    let Ok(expected) = outcome.parse::<f64>() else { return false };
    let decimals = outcome
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.chars().take_while(char::is_ascii_digit).count());
    let tolerance = 0.51 / 10_f64.powi(i32::try_from(decimals).unwrap_or(i32::MAX));
    (result - expected).abs() <= tolerance + expected.abs() * 1e-15
}

#[test]
fn every_validation_case_agrees() {
    let document = Document::parse(TESTS).unwrap();
    let cases = cases(&document, "validation");
    assert_eq!(cases.len(), 558);
    let disagreements: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let unit = case.attribute("unit").unwrap();
            let valid = case.attribute("valid") == Some("true");
            let parsed = unit.parse::<Unit>();
            (parsed.is_ok() != valid).then(|| {
                format!("{} `{unit}`, valid {valid}: {parsed:?}", case.attribute("id").unwrap())
            })
        })
        .collect();
    assert!(disagreements.is_empty(), "{disagreements:#?}");
}

#[test]
fn every_conversion_case_agrees() {
    let document = Document::parse(TESTS).unwrap();
    let cases = cases(&document, "conversion");
    assert_eq!(cases.len(), 30);
    let disagreements: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let attribute = |name| case.attribute(name).unwrap();
            let value: f64 = attribute("value").parse().unwrap();
            let from: Unit = attribute("srcUnit").parse().unwrap();
            let to: Unit = attribute("dstUnit").parse().unwrap();
            let converted = from.convert(value, &to);
            let outcome = attribute("outcome");
            (!converted.is_ok_and(|converted| matches(converted, outcome)))
                .then(|| format!("{} wanted {outcome}: {converted:?}", attribute("id")))
        })
        .collect();
    assert!(disagreements.is_empty(), "{disagreements:#?}");
}
