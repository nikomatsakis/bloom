# Flora component interface

Every flora implements the same WIT world. Bloom supplies the trust-but-verify context when it asks a declaration to check a criterion.

> **`A-flora-component`**: **Bloom checks kinds through a shared WebAssembly component interface**
> Property: Each flora implements the `flora` world specified in `design/flora.wit`, shown in the [WIT draft](#wit-draft). Bloom discovers declared tags and kind handles through this interface. For authored declarations, Bloom passes a `parse` resource for the selected declaration to `kind.instantiate`. Its `tree-json()` method returns the source and selected syntax tree as a Bloom JSON snapshot. Bloom calls `analyze`, `blossom`, `present`, and `check` on the returned declaration resource. It lends the declaration a host-owned `check-context` for the duration of each `check` call. Each call also receives the stack of implementation outline IDs supplied by enclosing declarations, ordered outermost to innermost. The stack can be empty.
> Authority: `R-flora-vocabulary`; `R-verification-graph`; `R-declaration-presentation`
> - Criterion `discovery` [test]: Load two independently built flora through the same host bindings. From each, obtain its declared tags and a kind resource and read the expected grammar from that resource.
> - Criterion `parsed-instance` [test]: Parse two adjacent named structs in a `rust.struct` section. Read the JSON from each parse resource and check that its root covers only the corresponding struct. Instantiate each declaration and check that its name and analysis describe only that struct, including on a later call after instantiation returns.
> - Criterion `check-context` [test]: Invoke `check` on two declarations of the same kind with distinct host validation contexts. Check in the host that each invocation receives a borrow of the context associated with its declaration.
> - Criterion `enclosing-outlines` [test]: Check identical diagrams in sibling functions `equip` and `unequip` under a module. Have the module and each function supply an outline ID. Observe `[module, equip]` and `[module, unequip]` respectively, and an empty list for a standalone diagram with no enclosing outline.

## Presentation calls

`present` receives a requested format and an occurrence identifier. It returns a tagged fragment, page resource definitions, and optional initialization, or an explicit rendering error. It takes no verification context. The [presentation contract](presentation.md) defines resource equality, conflict handling, dependency ordering, and host assembly. Calling `present` does not implicitly call `check`.

The `presentation` interface contains value types; the operation lives on the declaration resource. Its resource keys identify page dependencies, independently of declaration names and graph IDs.

## WIT draft

The `verification-host` world groups the host imports. Its `verification` interface defines the `check-context` resource. The operations that a flora may invoke on that resource are open for review.

The [nested flowchart example](design-documents/composition.md#enclosing-outlines-during-verification) explains how a verifier uses the stack to find its subject. Whether `blossom` should receive the same stack remains open.

The [Wasm flora example](wasm.md#bloom-describing-bloom) shows how to specify that resource inside a Markdown design discussion.

```wit
{{#include ../design/flora.wit}}
```
