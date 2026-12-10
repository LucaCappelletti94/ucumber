//! Writes the generated files of `ucumber` from their sources.
//!
//! `parser` writes the lexer `src/tokens.rs` from the `match` block of
//! `grammar/ucum.lalrpop`, and `src/ucum.rs` from the rest of the grammar with
//! LALRPOP.
//! `table` checks the four properties of `ucum/ucum-essence.xml`, evaluates
//! its definitions with the committed parser and writes `src/table.rs` and
//! the fuzzing dictionary `fuzz/ucum.dict`.

use std::{fs, path::Path};

use anyhow::{Context, bail};

mod essence;
#[path = "../../src/grammar.rs"]
mod grammar;
#[path = "../../src/hash.rs"]
mod hash;
mod lexer;
mod perfect;
mod properties;
mod render;
mod resolve;

fn main() -> anyhow::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("the generator lies inside the workspace")?;
    match std::env::args().nth(1).as_deref() {
        Some("parser") => parser(root),
        Some("table") => table(root),
        _ => bail!("usage: ucumber-generator parser|table"),
    }
}

fn parser(root: &Path) -> anyhow::Result<()> {
    let grammar = fs::read_to_string(root.join("grammar/ucum.lalrpop"))
        .context("reading grammar/ucum.lalrpop")?;
    let split = lexer::split(&grammar)?;
    fs::write(root.join("src/tokens.rs"), split.tokens).context("writing src/tokens.rs")?;
    let directory = std::env::temp_dir().join(format!("ucumber-grammar-{}", std::process::id()));
    fs::create_dir_all(&directory).context("creating a directory for the split grammar")?;
    fs::write(directory.join("ucum.lalrpop"), split.grammar)
        .context("writing the split grammar")?;
    let generated = lalrpop::Configuration::new()
        .set_in_dir(&directory)
        .set_out_dir(root.join("src"))
        .force_build(true)
        .process()
        .map_err(|error| anyhow::anyhow!("{error}"))
        .context("generating the parser");
    fs::remove_dir_all(&directory).context("removing the split grammar")?;
    generated
}

fn table(root: &Path) -> anyhow::Result<()> {
    let xml = fs::read_to_string(root.join("ucum/ucum-essence.xml"))
        .context("reading ucum/ucum-essence.xml")?;
    let essence = essence::read(&xml)?;
    let units = properties::simple_units(&essence).map_err(|violations| {
        let lines: Vec<String> = violations.iter().map(ToString::to_string).collect();
        anyhow::anyhow!(
            "the table breaks the properties that keep its units unambiguous:\n{}",
            lines.join("\n")
        )
    })?;
    let resolved = resolve::resolve(&essence, &units)?;
    let source = render::render(&essence, &resolved, &units)?;
    fs::write(root.join("src/table.rs"), source).context("writing src/table.rs")?;
    fs::write(root.join("fuzz/ucum.dict"), render::dictionary(&essence)?)
        .context("writing fuzz/ucum.dict")?;
    Ok(())
}
