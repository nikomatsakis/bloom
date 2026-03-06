mod bloom_map;
mod parse;

use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("examples/flashcards.bloom"));

    let source = std::fs::read_to_string(&path)?;
    let map = parse::parse_bloom(&source)?;

    println!("{map:#?}");

    Ok(())
}
