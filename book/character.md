# Specifying Rust declarations

The Rust flora starts with Rust's top-level grammar for declarations. At most positions within a declaration, the author can substitute an *intention expression*: natural language enclosed in matching runs of two or more single quotes (`''foo''` or `'''foo'''`). The grammar position determines what the expression describes.

> **`A-rust-declaration-grammar`**: **Rust declarations admit intention expressions at most grammar positions**
> Property: The Rust flora takes Rust's top-level declaration grammar as its base and admits intention expressions at most positions within it. A function body places `paragraphs[#code]` between literal braces, where `#code` refers to the context declared by the core flora.
> Authority: `R-rust-declaration-intent`
> - Criterion `declarations` [test]: Parse a Rust struct with concrete named fields and a function signature with concrete parameter and return types and an intention body. Check that the declaration kinds, names, fields, parameters, and return type are preserved.
> - Criterion `intention-positions` [test]: Parse the `Character` example below with each supported delimiter form. Check that the parser recognizes one intention as the type of `attributes` and the other as a whole field entry. The concrete `name` field retains its type.
> - Criterion `function-body` [test]: For the same function signature, accept a body containing only intent and one mixing intent with an item whose kind references the core `#code` context. Reject an item whose kind does not support that context.

For example, a function can specify its Rust signature and describe its behavior with an intent on the next line.

```text
fn item_count(character: &Character) -> usize {
    ''count carried and equipped items''
}
```
The remaining positions that admit intention expressions can be worked out declaration by declaration.

## A struct declaration

Suppose we want to pin down a character's name and attribute scores while leaving its inventory layout to the implementer. A passage in `character.md` could read like this:

```markdown
Inventory layout can change as the game grows. Attribute scores must stay between 1 and 18.

:::{bloom} rust.struct
#[derive(Serialize)]
struct Character {
    name: String,
    attributes: ''map from attribute names to integers from 1-18'',
    ''data to store the inventory'',
}
:::
```

This declaration belongs to the Rust `struct` kind. The intention on `attributes` describes the type of one named field. The inventory intention occupies a whole field position and can describe several Rust fields together.

Bloom’s paragraph rule keeps `#[derive(Serialize)]` with the following `struct Character` and passes both to the Rust flora. The Rust flora parses the attribute and determines what it means for verification.
