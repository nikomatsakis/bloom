use std::collections::HashMap;

use determinishtic::Determinishtic;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::bloom_map::{BloomMap, ItemId, ItemKind, RegisteredItem};

const BLOOM_SYSTEM_PROMPT: &str = "\
You are executing a function in a Bloom program. Bloom is a modeling language \
that looks like Rust with implementation details replaced by natural language \
in /* */ blocks.

Your job: execute the function described below and return its result as a string.

Values are represented as strings. They can be structured (like RON or JSON) \
or natural language descriptions (like \"an even number between 10 and 20\"). \
The key is that they make sense for the return type — use your judgment.

You have two tools:
- lookup(id): See the source definition of a type, function, or impl block.
- call(id, args): Call another Bloom function with the given arguments. \
  args is a map of parameter names to string values.

Items you can see have short IDs in brackets like [1a] — use these IDs \
with the lookup and call tools.";

#[derive(Deserialize, JsonSchema)]
struct LookupInput {
    /// The ID of the item to look up (from brackets in the source).
    id: String,
}

#[derive(Serialize, JsonSchema)]
struct LookupOutput {
    source: String,
}

#[derive(Deserialize, JsonSchema)]
struct CallInput {
    /// The ID of the function to call (from brackets in the source).
    id: String,
    /// Map of parameter names to string values.
    args: HashMap<String, String>,
}

#[derive(Serialize, JsonSchema)]
struct CallOutput {
    result: String,
}

/// Execute a Bloom function by prompting the LLM with its body and parameters.
pub fn interpret<'a>(
    d: &'a Determinishtic,
    map: &'a BloomMap,
    entry_id: ItemId,
    args: HashMap<String, String>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<String>> + Send + 'a>> {
    Box::pin(interpret_inner(d, map, entry_id, args))
}

async fn interpret_inner(
    d: &Determinishtic,
    map: &BloomMap,
    entry_id: ItemId,
    args: HashMap<String, String>,
) -> anyhow::Result<String> {
    let item = map
        .get(entry_id)
        .ok_or_else(|| anyhow::anyhow!("no item with id {entry_id}"))?;

    let source = map.source_text(item);

    // Build the prompt
    let mut prompt = String::new();
    prompt.push_str("## Function to execute\n\n");
    prompt.push_str(&format!("[{}] {}\n\n", entry_id, source));

    // Add parameter values if any
    if !args.is_empty() {
        prompt.push_str("## Parameter values\n\n");
        for (name, value) in &args {
            prompt.push_str(&format!("- `{name}` = {value}\n"));
        }
        prompt.push_str("\n");
    }

    // Add visible items (everything in the map, with IDs)
    prompt.push_str("## Available items\n\n");
    prompt.push_str(
        "Use lookup(id) to see full definitions. Use call(id, args) to invoke functions.\n\n",
    );
    for top_item in map.items() {
        if top_item.id == entry_id {
            continue; // skip the function we're executing
        }
        append_item_summary(&mut prompt, top_item);
        for child in &top_item.children {
            prompt.push_str("  ");
            append_item_summary(&mut prompt, child);
        }
    }

    // Execute via determinishtic
    let result: String = d
        .think()
        .textln(BLOOM_SYSTEM_PROMPT)
        .textln("")
        .text(&prompt)
        .define_tool(
            "lookup",
            "Look up the source definition of a type, function, or impl block by its ID",
            async |input: LookupInput, _cx| {
                let id: ItemId = input.id.parse().map_err(|e| {
                    agent_client_protocol::Error::new(-1, format!("invalid id '{}': {e}", input.id))
                })?;
                let item = map.get(id).ok_or_else(|| {
                    agent_client_protocol::Error::new(-1, format!("no item with id '{}'", input.id))
                })?;
                let source = map.source_text(item);
                let mut result = format!("[{}] {}", id, source);
                if !item.children.is_empty() {
                    result.push_str("\n\nChild items:\n");
                    for child in &item.children {
                        result.push_str("  ");
                        append_item_summary(&mut result, child);
                    }
                }
                Ok(LookupOutput { source: result })
            },
            agent_client_protocol::tool_fn_mut!(),
        )
        .define_tool(
            "call",
            "Call a Bloom function with the given arguments. Returns the result as a string.",
            async |input: CallInput, _cx| {
                let id: ItemId = input.id.parse().map_err(|e| {
                    agent_client_protocol::Error::new(-1, format!("invalid id '{}': {e}", input.id))
                })?;
                let result = interpret(d, map, id, input.args).await.map_err(|e| {
                    agent_client_protocol::Error::new(-1, format!("call failed: {e}"))
                })?;
                Ok(CallOutput { result })
            },
            agent_client_protocol::tool_fn_mut!(),
        )
        .await?;

    Ok(result)
}

/// Append a one-line summary of an item (with its ID) to a string.
fn append_item_summary(out: &mut String, item: &RegisteredItem) {
    match &item.kind {
        ItemKind::Struct { name } => {
            out.push_str(&format!("[{}] struct {name}\n", item.id));
        }
        ItemKind::Enum { name } => {
            out.push_str(&format!("[{}] enum {name}\n", item.id));
        }
        ItemKind::Fn { name } => {
            out.push_str(&format!("[{}] fn {name}(...)\n", item.id));
        }
        ItemKind::Trait { name } => {
            out.push_str(&format!("[{}] trait {name}\n", item.id));
        }
        ItemKind::Impl {
            trait_name,
            self_type,
        } => match trait_name {
            Some(t) => {
                out.push_str(&format!(
                    "[{}] impl {} for {}\n",
                    item.id, t.pattern, self_type.pattern
                ));
            }
            None => {
                out.push_str(&format!("[{}] impl {}\n", item.id, self_type.pattern));
            }
        },
    }
}
