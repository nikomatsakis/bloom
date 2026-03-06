mod parse;
mod program;

use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("examples/flashcards.bloom"));

    let source = std::fs::read_to_string(&path)?;
    let program = parse::parse_bloom(&source)?;

    println!("{program:#?}");

    Ok(())
}
