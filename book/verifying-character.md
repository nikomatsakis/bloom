# Verifying `Character`

Given the [`Character` declaration](character.md), how does the Rust flora decide whether the implementation satisfies it?

## Finding the implementation

```rust,ignore
#[bloom(character.Character)]
#[derive(Serialize)]
struct Character {
    name: String,
    attributes: BTreeMap<String, AttributeScore>,
    pack: Vec<Item>,
    equipped: Vec<Item>,
}
```

Bloom must find exactly one Rust struct annotated with `#[bloom(character.Character)]`. Zero matches leave the declaration without an implementation. Two matches leave it ambiguous. With one match, the verifier has a specific struct whose fields it can inspect.

For this example, assume `AttributeScore` enforces the inclusive range 1–18, `pack` contains carried items, and `equipped` contains worn items. These facts would need support from the implementation. A type name alone gives insufficient evidence for the numeric bounds.

## Assigning fields and assessing intent

1. Each named field claims its Rust counterpart by name. `name` must have type `String`. `attributes` must exist even though the author described its type in prose. A missing named field fails its criterion.
2. For `attributes`, the model assesses whether the map and the definition of `AttributeScore` satisfy the quoted type description. A map with unrestricted integer values would require further evidence for the bounds.
3. The model receives the remaining Rust fields and the prose field entries together. Here it can assign `pack` and `equipped` to inventory and explain how both contribute. If the Bloom author adds `''data to track active quests''` and the Rust author adds `quest_log`, the model considers both descriptions in one assignment. A Rust field can be claimed only once.
4. The verifier checks coverage. Add `cached_hash: u64` to the Rust struct and the assignment above leaves `cached_hash` unclaimed. The original declaration fails. Put `..` on a final line after the inventory entry in the Bloom struct and that same assignment passes. Removing `name` still fails, as would an implementation with no inventory storage.

## Rendering a criterion as a prompt

For the quoted type of `attributes`, a possible Markdown rendering is:

> Does the type of `Character.attributes` represent a map from attribute names to integers from 1 through 18? Identify the key and value types and cite the definition or constraint that establishes the bounds.

The criterion for the concrete `name: String` field can also be rendered in Markdown and checked directly in code. An open design question is how the inventory and active-quest criteria refer to their shared field assignment.
