# Flora component interface

Every flora implements the same WIT world. Bloom supplies the trust-but-verify context when it asks a declaration to check a criterion.

> **`A-flora-component`**: **Bloom checks kinds through a shared WebAssembly component interface**
> Property: Each flora implements the `flora` world in the [WIT draft](#wit-draft). Discovery returns contexts and kind handles. `kind.instantiate` receives a selected parse snapshot, parent, context values, and a borrowed Bloom context. Declaration resources expose contents, incoming/outgoing link contributions, criteria, buds, rendering, and incoming-link validation. Criterion resources assess through a borrowed check context. Authored and generated buds retain identities and optional child address components. Parent-supplied context values identify the subjects constrained by children.
> Authority: `R-flora-vocabulary`; `R-verification-graph`; `R-declaration-presentation`; `R-declaration-links`
> - Criterion `discovery` [test]: Load two independently built flora through the same host bindings. From each, obtain its declared contexts and a kind resource and read the expected grammar from that resource.
> - Criterion `parsed-instance` [test]: Parse two adjacent named structs in a `rust.struct` section. Read each selected parse snapshot and check that its root covers only the corresponding struct. Instantiate each declaration and check that its name and contents describe only that struct, including on a later call after instantiation returns.
> - Criterion `check-context` [test]: Invoke `assess` on criteria of two declarations of the same kind with distinct host validation contexts. Check in the host that each invocation receives a borrow of the context associated with its declaration.
> - Criterion `incoming-links` [test]: Link two outline nodes to one declaration with different option lists and bodies. Invoke validation and then a criterion check; inspect the same source NodeIds, options, and bodies in both calls. Confirm that a sibling declaration receives neither link.
> - Criterion `validate-link` [test]: Invoke validation on two instances of one kind. Through the supplied host context inspect each link’s source node and return different decisions based on instance contents and link inputs. Report an error for rejection or a failed call, retaining the explanation and source location; acceptance does not mark a criterion satisfied.
> - Criterion `blossom-products` [test]: Return a source-free declaration handle with child component `Foo`, distinct from its optional declaration name. Observe that the host retains the handle and assigns the child address under its parent without constructing an outline selector.
> - Criterion `enclosing-outlines` [test]: Instantiate identical diagrams under sibling functions with distinct implementation outline IDs supplied through context values. Observe each child receiving its own enclosing subject; a standalone child receives no invented enclosing subject. Preserve multiple enclosing subjects when the context contract requires them.

## Bloom context and declaration views

A host-owned `bloom-context` resolves declaration paths and finds all declarations with a given name. It returns opaque host-owned `declaration-view` resources. These expose identity, optional name, flora and kind path, optional source and parse tree, serialized contents, and criterion identities. They never expose the defining flora's declaration resource. Generated declarations can have neither source nor parse tree. A flora may privately cache its own objects; no cross-flora downcast protocol is required.

The draft supplies this context to instantiation, bud construction, and link-contribution methods. `check-context.bloom()` provides the same lookup operations within an assessment's observation scope. Criterion results are obtained through `check-context.read` using the criterion identity: the host assesses on demand and returns the complete evidence record only for a satisfied criterion. Unsatisfied prerequisites and dependency cycles are errors.

Complete project lookup must include later files and nested declarations. Construction-time lookup against an unfinished index reports `index-unavailable`; callers cannot treat it as a definitive absence. Semantic checks such as an anchor's authority validation run against the completed index. The exact scheduling of index construction and recursive bud construction remains a lifecycle design question.

A declaration view is scoped to the context that issued it. Its inspected metadata and contents, and lookup result collections including empty and ambiguous results, are recorded during assessment. Adding another same-named declaration invalidates a prior unique-name resolution. The host rejects use after the issuing scope ends, even though WIT cannot express that lifetime statically. Other evidence invalidation policy remains open.

> **`A-declaration-view`**: **Cross-flora inspection exposes tracked host views without foreign resources**
> Property: Bloom contexts return host-owned views exposing generic declaration data and criterion identities without transferring another flora's declaration resource. Assessment-issued views and searches share their check context's observation scope and expire with it. Required criterion results use the check context's satisfied-result semantics.
> Authority: `R-flora-vocabulary`; `R-declaration-links`; `R-verification-graph`
> - Criterion `generic-data` [test]: Inspect declarations from two flora and a generated bud. Preserve identity, flora/kind, contents, criteria, and available provenance; report absent source/tree honestly without returning foreign declaration handles.
> - Criterion `search-observations` [test]: Record empty, unique, and ambiguous searches. Add a second same-named declaration after a successful unique resolution; invalidate that result even though the original declaration's contents did not change.
> - Criterion `scope` [test]: Inspect a view during assessment and verify its observations belong to that assessment. Retain the handle after the scope ends and reject further data access.
> - Criterion `criterion-result` [test]: Obtain criterion identities through a view and read their complete evidence through the check context. Assess an uncached prerequisite; propagate unsatisfaction and dependency-cycle errors rather than usable successful output.

## Links and bud addresses

`validate-incoming-link` receives a `link` and borrowed check context during loading. For an incoming link, `node-id` is its source; the receiver is its target. Options and body retain their authored values. Validation admits an association but does not establish criterion satisfaction. Anchor authority well-formedness is a criterion, not a mandatory generic loading check.

`incoming-links` and `outgoing-links` contribute edges; check-context queries inspect the assembled graph. `node-id` is a variant of outline address or fresh identity. The host directory allocates identities and stores parent/name metadata; it does not store or return flora resources. Unresolved anchor authorities produce no fabricated edge and are reported by `well-formed`.

`buds` exposes authored children and generated declarations with optional child components. The host checks component validity and uniqueness beneath the parent. Named-list contributions belong to their destination owner. The [blossoming contract](flora.md#A-blossoming) retains original and intermediate forms together.

## Presentation calls

`render` receives a requested format and occurrence identifier and returns a fragment, page resources, and optional initialization. It does not assess criteria. The `rendering` interface defines the exchanged values; [Presenting declarations](presentation.md) defines host assembly.

## WIT draft

The host imports include identity, directory, inspection, graph, rendering, and verification. Flora export declarations and kinds/contexts. Imported host interfaces exchange their own resources and transferable data, avoiding dependencies on another component's exported declaration type.

```wit
{{#include ../design/flora.wit}}
```
