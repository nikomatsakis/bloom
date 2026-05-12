use std::collections::HashMap;
use std::path::PathBuf;

use agent_client_protocol_tokio::AcpAgent;
use anyhow::Context;
use bloom::{bloom_map, interpret, parse};
use determinishtic::Determinishtic;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("examples/flashcards.bloom"));

    // Check for --entry flag
    let mut entry_name = "main".to_string();
    while let Some(arg) = args.next() {
        if arg == "--entry" {
            entry_name = args.next().context("--entry requires a function name")?;
        }
    }

    let source = std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let items = parse::parse_bloom(&source)?;

    let mut map = bloom_map::BloomMap::new();
    map.add_file(&path.to_string_lossy(), &source, items);

    let entry = map
        .find_by_name(&entry_name)
        .with_context(|| format!("no function named `{entry_name}`"))?;
    let entry_id = entry.id;

    let agent = AcpAgent::zed_claude_code();
    let d = Determinishtic::new(agent).await?;
    let result = interpret::interpret(&d, &map, entry_id, HashMap::new()).await?;

    println!("{result}");

    Ok(())
}
