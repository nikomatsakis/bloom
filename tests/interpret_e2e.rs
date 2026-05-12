//! End-to-end integration tests for the Bloom interpreter.
//!
//! These tests actually execute Bloom pseudocode by spinning up a real LLM agent
//! subprocess (via `AcpAgent::zed_claude_code()`). Because of that, they:
//!
//! * are marked `#[ignore]` by default, so `cargo test` remains fast and offline;
//! * assume `npx` is available and that Claude Code's ACP bridge
//!   (`@zed-industries/claude-code-acp`) can reach an Anthropic API credential on
//!   the host (same requirements as running `cargo run --` on an example);
//! * make *semantic* assertions (contains / regex) because LLM output is
//!   non-deterministic — the point is to verify the plumbing, not to pin the
//!   model's wording.
//!
//! Run them with:
//!
//! ```text
//! cargo test --test interpret_e2e -- --ignored --test-threads=1 --nocapture
//! ```
//!
//! `--test-threads=1` is strongly recommended so we don't spawn many LLM
//! subprocesses in parallel.

use std::collections::HashMap;
use std::time::Duration;

use agent_client_protocol_tokio::AcpAgent;
use anyhow::Context;
use bloom::bloom_map::BloomMap;
use bloom::{interpret, parse};
use determinishtic::Determinishtic;

/// How long to wait for an LLM to finish before considering the test a failure.
///
/// Claude Code sessions can be slow to warm up, especially via `npx`, so we
/// budget generously. Individual tests can override this if needed.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(180);

/// Parse the given Bloom source, run `entry` through the interpreter with `args`,
/// and return the resulting string.
///
/// The Bloom program is given a synthetic file path of `"test.bloom"` inside the
/// map — sufficient for the interpreter, which uses spans and IDs rather than
/// paths.
async fn run_bloom(
    source: &str,
    entry: &str,
    args: HashMap<String, String>,
) -> anyhow::Result<String> {
    let items = parse::parse_bloom(source)?;

    let mut map = BloomMap::new();
    map.add_file("test.bloom", source, items);

    let entry_item = map
        .find_by_name(entry)
        .with_context(|| format!("test bug: no entry named `{entry}` in source"))?;
    let entry_id = entry_item.id;

    let agent = AcpAgent::zed_claude_code();
    let d = Determinishtic::new(agent).await?;

    let fut = interpret::interpret(&d, &map, entry_id, args);
    tokio::time::timeout(DEFAULT_TIMEOUT, fut)
        .await
        .context("interpreter timed out waiting for LLM")?
}

/// Return true if `s` contains a digit run equal to `expected` (ignoring other
/// characters around it). Useful because LLMs may return `"14"`, `"= 14"`,
/// `"The answer is 14."`, etc.
fn contains_number(s: &str, expected: i64) -> bool {
    let target = expected.to_string();
    // Find `target` surrounded by non-digit boundaries.
    let bytes = s.as_bytes();
    let needle = target.as_bytes();
    for i in 0..=bytes.len().saturating_sub(needle.len()) {
        if &bytes[i..i + needle.len()] == needle {
            let before_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
            let after_ok =
                i + needle.len() == bytes.len() || !bytes[i + needle.len()].is_ascii_digit();
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Smallest possible happy path: a single arithmetic function, one argument.
///
/// Verifies the full pipeline: parse → BloomMap → interpret → LLM returns a
/// string containing the expected number.
#[tokio::test]
#[ignore = "requires a real LLM agent (run with --ignored)"]
async fn double_a_number() -> anyhow::Result<()> {
    let src = r#"
fn double(x: u32) -> u32 {
    /* return x multiplied by 2 */
}
"#;

    let mut args = HashMap::new();
    args.insert("x".to_string(), "7".to_string());

    let result = run_bloom(src, "double", args).await?;
    eprintln!("double(7) => {result:?}");

    assert!(
        contains_number(&result, 14),
        "expected result to contain the number 14, got: {result:?}"
    );
    Ok(())
}

/// A simple string function — verifies we can pass and receive string-shaped
/// values through the interpreter.
#[tokio::test]
#[ignore = "requires a real LLM agent (run with --ignored)"]
async fn greet_by_name() -> anyhow::Result<()> {
    let src = r#"
fn greet(name: String) -> String {
    /* return a short friendly English greeting that includes the name verbatim,
       for example "Hello, Alice!" */
}
"#;

    let mut args = HashMap::new();
    args.insert("name".to_string(), "Alice".to_string());

    let result = run_bloom(src, "greet", args).await?;
    eprintln!("greet(Alice) => {result:?}");

    assert!(
        result.to_lowercase().contains("alice"),
        "expected greeting to mention `Alice`, got: {result:?}"
    );
    Ok(())
}

/// Branching: the LLM has to pick between three discrete answers based on the
/// numeric input. We check each branch produces the expected label.
#[tokio::test]
#[ignore = "requires a real LLM agent (run with --ignored)"]
async fn sign_of_number() -> anyhow::Result<()> {
    let src = r#"
fn sign(x: i32) -> String {
    /* return the string "positive" if x > 0,
       "negative" if x < 0, or "zero" if x == 0.
       Return only that single word, in lowercase, with no surrounding punctuation. */
}
"#;

    for (input, expected) in [("5", "positive"), ("-3", "negative"), ("0", "zero")] {
        let mut args = HashMap::new();
        args.insert("x".to_string(), input.to_string());

        let result = run_bloom(src, "sign", args).await?;
        eprintln!("sign({input}) => {result:?}");

        assert!(
            result.to_lowercase().contains(expected),
            "sign({input}): expected {expected:?}, got: {result:?}"
        );
    }
    Ok(())
}

/// Exercises the `call` tool: the entry function `quadruple` must invoke
/// `double` via the interpreter's call tool to get the right answer.
///
/// This is the key test that verifies recursive interpretation through the
/// `BloomMap` — not just a single-function prompt.
#[tokio::test]
#[ignore = "requires a real LLM agent (run with --ignored)"]
async fn quadruple_uses_double() -> anyhow::Result<()> {
    let src = r#"
fn double(x: u32) -> u32 {
    /* return x multiplied by 2 */
}

fn quadruple(x: u32) -> u32 {
    /* call `double` on x, then call `double` again on that result, and return it.
       You MUST use the `call` tool to invoke double — do not compute the answer yourself. */
}
"#;

    let mut args = HashMap::new();
    args.insert("x".to_string(), "3".to_string());

    let result = run_bloom(src, "quadruple", args).await?;
    eprintln!("quadruple(3) => {result:?}");

    assert!(
        contains_number(&result, 12),
        "expected result to contain the number 12 (3 * 4), got: {result:?}"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Helper-function unit tests (these DO run with plain `cargo test`).
// ---------------------------------------------------------------------------

#[test]
fn contains_number_matches_whole_token() {
    assert!(contains_number("14", 14));
    assert!(contains_number("The answer is 14.", 14));
    assert!(contains_number("= 14 =", 14));
    assert!(contains_number("double(7) = 14", 14));
}

#[test]
fn contains_number_rejects_substrings() {
    // 14 should not match inside 140 or 114.
    assert!(!contains_number("140", 14));
    assert!(!contains_number("114", 14));
    assert!(!contains_number("2140", 14));
}
