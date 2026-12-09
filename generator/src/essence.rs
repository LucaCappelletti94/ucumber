//! Reads the prefixes, base units and units of `ucum-essence.xml`.

use roxmltree::{Document, Node};

#[derive(Debug, thiserror::Error)]
pub enum EssenceError {
    #[error("reading the XML")]
    Xml(#[from] roxmltree::Error),
    #[error("a `{element}` has no attribute `{attribute}`")]
    MissingAttribute { element: String, attribute: &'static str },
    #[error("unit `{symbol}` has no `{element}`")]
    MissingElement { symbol: String, element: &'static str },
    #[error("the base units are {found:?}, the crate's exponents name {BASE_UNITS:?}")]
    BaseUnits { found: Vec<String> },
}

pub const BASE_UNITS: [&str; 7] = ["m", "s", "g", "rad", "K", "C", "cd"];

#[derive(Debug)]
pub struct Essence {
    pub version: String,
    pub revision_date: String,
    pub prefixes: Vec<PrefixEntry>,
    pub atoms: Vec<AtomEntry>,
}

#[derive(Debug)]
pub struct PrefixEntry {
    pub symbol: String,
    pub value: String,
}

#[derive(Debug)]
pub struct AtomEntry {
    pub symbol: String,
    pub metric: bool,
    pub arbitrary: bool,
    pub definition: Definition,
}

#[derive(Debug)]
pub enum Definition {
    Base { index: usize },
    Ratio { value: String, unit: String },
    Special { function: String, value: String, unit: String },
}

fn attribute(node: Node<'_, '_>, name: &'static str) -> Result<String, EssenceError> {
    node.attribute(name).map(String::from).ok_or_else(|| {
        EssenceError::MissingAttribute {
            element: node.tag_name().name().to_owned(),
            attribute: name,
        }
    })
}

fn child<'document, 'input>(
    node: Node<'document, 'input>,
    symbol: &str,
    name: &'static str,
) -> Result<Node<'document, 'input>, EssenceError> {
    node.children()
        .find(|child| child.has_tag_name(name))
        .ok_or_else(|| EssenceError::MissingElement { symbol: symbol.to_owned(), element: name })
}

/// Reads the table, with the base units first in the order of the crate's
/// exponents.
pub fn read(xml: &str) -> Result<Essence, EssenceError> {
    let document = Document::parse(xml)?;
    let root = document.root_element();
    let elements = || root.children().filter(Node::is_element);
    let mut prefixes = Vec::new();
    let mut bases = Vec::new();
    let mut atoms = Vec::new();
    for node in elements() {
        match node.tag_name().name() {
            "prefix" => {
                let symbol = attribute(node, "Code")?;
                let value = attribute(child(node, &symbol, "value")?, "value")?;
                prefixes.push(PrefixEntry { symbol, value });
            }
            "base-unit" => bases.push(attribute(node, "Code")?),
            "unit" => {
                let symbol = attribute(node, "Code")?;
                let value = child(node, &symbol, "value")?;
                let definition = if node.attribute("isSpecial") == Some("yes") {
                    let function = child(value, &symbol, "function")?;
                    Definition::Special {
                        function: attribute(function, "name")?,
                        value: attribute(function, "value")?,
                        unit: attribute(function, "Unit")?,
                    }
                } else {
                    Definition::Ratio {
                        value: attribute(value, "value")?,
                        unit: attribute(value, "Unit")?,
                    }
                };
                atoms.push(AtomEntry {
                    metric: attribute(node, "isMetric")? == "yes",
                    arbitrary: node.attribute("isArbitrary") == Some("yes"),
                    symbol,
                    definition,
                });
            }
            _ => {}
        }
    }
    if bases != BASE_UNITS {
        return Err(EssenceError::BaseUnits { found: bases });
    }
    let base_atoms = bases.into_iter().enumerate().map(|(index, symbol)| {
        AtomEntry { symbol, metric: true, arbitrary: false, definition: Definition::Base { index } }
    });
    Ok(Essence {
        version: attribute(root, "version")?,
        revision_date: attribute(root, "revision-date")?,
        prefixes,
        atoms: base_atoms.chain(atoms).collect(),
    })
}

#[cfg(test)]
pub fn sample(prefixes: &str, units: &str) -> String {
    format!(
        r#"<root xmlns="http://unitsofmeasure.org/ucum-essence" version="0" revision-date="2000-01-01">
{prefixes}
<base-unit Code="m"/><base-unit Code="s"/><base-unit Code="g"/><base-unit Code="rad"/><base-unit Code="K"/><base-unit Code="C"/><base-unit Code="cd"/>
{units}
</root>"#
    )
}

#[cfg(test)]
mod tests {
    use super::{Definition, EssenceError, read, sample};

    #[test]
    fn units_follow_the_base_units() {
        let essence = read(&sample(
            r#"<prefix Code="k"><value value="1e3"/></prefix>"#,
            r#"<unit Code="L" isMetric="yes"><value Unit="dm3" value="1"/></unit>
<unit Code="Cel" isMetric="yes" isSpecial="yes"><value Unit="cel(1 K)"><function name="Cel" value="1" Unit="K"/></value></unit>
<unit Code="[IU]" isMetric="yes" isArbitrary="yes"><value Unit="1" value="1"/></unit>"#,
        ))
        .unwrap();
        assert_eq!(essence.prefixes[0].value, "1e3");
        let symbols: Vec<&str> = essence.atoms.iter().map(|atom| atom.symbol.as_str()).collect();
        assert_eq!(symbols, ["m", "s", "g", "rad", "K", "C", "cd", "L", "Cel", "[IU]"]);
        assert!(matches!(essence.atoms[4].definition, Definition::Base { index: 4 }));
        assert!(
            matches!(&essence.atoms[8].definition, Definition::Special { function, unit, .. } if function == "Cel" && unit == "K")
        );
        assert!(essence.atoms[9].arbitrary);
    }

    #[test]
    fn base_units_in_another_order_are_refused() {
        let xml = sample("", "").replace(
            r#"<base-unit Code="m"/><base-unit Code="s"/>"#,
            r#"<base-unit Code="s"/><base-unit Code="m"/>"#,
        );
        assert!(matches!(read(&xml), Err(EssenceError::BaseUnits { .. })));
    }
}
