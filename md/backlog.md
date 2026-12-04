# Idea backlog

This chapter retains ideas for later design. Entries are not implemented features
or commitments to a build order; the [roadmap](./roadmap.md) describes the current
component work. Keep examples and open questions here until we take up an idea.

## Extensible declaration kinds

**Deferred.** Bloom should let authors add new kinds of declarations. EBNF should
be provided by an extension, rather than becoming a core Bloom construct. The
extension mechanism itself still needs design.

One possible spelling is:

```text
ebnf SurfaceSyntax {
    Assignment = target:Name "=" value:Expression
}
```

`SurfaceSyntax` would be the newly declared name. Productions could refer to
existing Bloom data declarations, with labels binding parts of a production to
fields. Helper productions would need a way to remain local to the grammar.
Sequence elements would use juxtaposition, without separating commas. This is
a syntax sketch, not an addition to the current grammar.

Questions to return to:

- How are extensions defined, discovered, imported, and named?
- How does a parser delimit an extension's body and preserve it when support for
  that extension is unavailable?
- How do extension declarations and their named parts participate in resolution,
  claims, evidence, editor support, and rendering?
- How are references to existing data distinguished from new helper productions?
- How can several representations describe the same conceptual data?

Other possible uses include wire formats, binary layouts, schemas, JSON schemas,
and examples relating a concrete representation to an expected value or error.
Mermaid diagrams may also fit this mechanism; their existing syntax remains
provisional while we defer that decision.

## Further prelude types

`Option<T>` and `Result<T, E>` are now modeled in the prelude. Candidates to
consider next, without adding them yet:

- [`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html): `Less`,
  `Equal`, and `Greater` make comparison results explicit.
- [`Bound<T>`](https://doc.rust-lang.org/std/ops/enum.Bound.html): `Included`,
  `Excluded`, and `Unbounded` could help specify range endpoints. Its relationship
  to Bloom's endpoint-pair types and predicated ranges needs design.
- [`Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html): a named
  elapsed-time quantity could avoid unqualified numeric timeout fields. Bloom's
  units, precision, and representation would need their own definition.

Bloom already has collection syntax for lists, maps, and sets. Concrete storage
and ownership types can be considered with implementation profiles as those
needs arise.
