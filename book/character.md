# Specifying a character

Bloom is a metastructure for specification. Suppose we want to pin down a character's name and attribute scores while leaving its inventory layout to the implementer. We can express all three choices in `character.bloom`.

```text
#[derive(Serialize)]
struct Character {
    name: String,
    attributes: 'map from attribute names to integers from 1-18',
    'data to store the inventory',
}
```

This declaration belongs to the Rust struct *variety*. The Rust grammar in Bloom describes declarations and omits function bodies. At any grammar position the author can substitute natural language, delimited by single quotes (`'foo'`) or by matching runs of three or more single quotes (`'''foo'''`). The surrounding grammar determines what the words describe. Here the first quotation occupies a type position. The second occupies a field position and can describe several Rust fields together.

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
3. The model receives the remaining Rust fields and the prose field entries together. Here it can assign `pack` and `equipped` to inventory and explain how both contribute. If the Bloom author adds `'data to track active quests'` and the Rust author adds `quest_log`, the model considers both descriptions in one assignment. A Rust field can be claimed only once.
4. The verifier checks coverage. Add `cached_hash: u64` to the Rust struct and the assignment above leaves `cached_hash` unclaimed. The original declaration fails. Put `..` on a final line after the inventory entry in the Bloom struct and that same assignment passes. Removing `name` still fails, as would an implementation with no inventory storage.

> **`A-struct-coverage`**: **A Bloom struct accounts for every Rust field unless the author writes `..`**
> Property: Named fields claim their counterparts first. Prose entries share the remaining fields in a disjoint assignment. A trailing `..` permits leftover implementation fields while preserving every explicit obligation.
> Authority: `R-field-coverage`
> - Criterion `assignment` [test]: Given two prose entries, accept a supported assignment of distinct remaining fields to both. Reject an assignment that reuses a named field or gives one field to both entries.
> - Criterion `remainder` [test]: Add an unrelated Rust field to an otherwise satisfied struct. The same assignment fails for incomplete coverage without `..` and passes with a trailing `..`.
> - Criterion `required-fields` [test]: With `..` present, remove a required named field or leave a prose entry without supporting fields. Each case fails its explicit obligation.

## From a declaration to the graph

A Bloom program is a set of declarations (also called definitions). Each declaration has a variety. Varieties are grouped into *flora*, plugins defined by WebAssembly modules typically written in Rust. A variety provides a name, a Tree-sitter grammar, labeled links to other declarations, and validation criteria. In the trust-but-verify graph each declaration is a node, its labeled links are edges, and its validation criteria are trust-but-verify criteria.

A criterion can be defined in Rust and can have a Markdown translation suitable for an LLM prompt. For the quoted type of `attributes`, a possible rendering is:

> Does the type of `Character.attributes` represent a map from attribute names to integers from 1 through 18? Identify the key and value types and cite the definition or constraint that establishes the bounds.

The criterion for the concrete `name: String` field can also be rendered in Markdown and checked directly in code. An open design question is how the inventory and active-quest criteria refer to their shared field assignment. Another is whether `#[derive(Serialize)]` requires that literal derive or expresses a serialization capability.
