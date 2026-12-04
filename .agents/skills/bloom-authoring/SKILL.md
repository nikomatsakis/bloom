---
name: bloom-authoring
description: Author and review Bloom models, declarations, and design conditions. Use when creating or editing .bloom files or developing Bloom authoring conventions.
---

# Bloom authoring

Bloom expresses selected design points for human–agent collaboration. Preserve
deliberate gaps; elaboration need not turn every intent into formal structure.
Use the repository's [grammar](../../../md/grammar.md) and
[principles](../../../md/principles.md) for current syntax and design constraints.
They take precedence over older examples in the source tree. This skill captures
authoring conventions, not a new grammar or an implemented lint pass.

## Fields describe data

Use a field's doc-comment to explain its purpose, meaning, and role. Use its type
to describe the kind of data stored. An intent string in a type position still
needs to describe data: a value, collection, mapping, record, tree, or alternative.

For a type position:

- Good: `'a map from user-ids to product-ids'`.
- Bad: `'tells you which products a customer likes'`.

Preserve the useful purpose statement as documentation:

```text
/// Tells you which products a customer likes.
likes: 'a map from user-ids to product-ids';
```

When the relevant identifier types exist, use a structured type instead:

```text
/// Tells you which products a customer likes.
likes: [UserId -> ProductId];
```

Cardinality is a design choice: use `[UserId -> {ProductId}]` only if the design
calls for a set of products per user. Do not change multiplicity while rewriting
prose as types.

Prefer existing named domain types. Express collections using `[T]`, maps with
`[K -> V]`, sets with `{T}`, and tuples with `(A, B)`. Keep intent for unmodeled
details, such as `'a content hash'` or `'an optional SourceReference'`; a named
data type can itself leave its structure expressed as intent.

When replacing a purpose-shaped type with a real type, retain the useful original
description as a doc-comment. Do not add comments that merely repeat the type.
Apply the same data-shape distinction to parameter and return types.

## Name domain concepts

Prefer named data types over scalar or unitless types such as `String`, `Int`,
or `Uint` when expressing a domain concept. The type should identify what the
value is: for example, use `DeclarationPath` for a model-qualified declaration
reference, `UserId` for a user identifier, or `Duration` for an elapsed time.
Do not rely on the field name or doc-comment alone to supply that distinction.

```text
/// The qualified model.path.to.declaration.
identity: DeclarationPath;
```

A named concept need not be implemented as a scalar wrapper. Its Bloom definition
can describe a logical structure in intent while leaving representation open.
Scalars remain useful when their value domain is itself the intended concept or
when describing an explicit representation choice; avoid them as stand-ins for
identities, units, and other meaningful domain distinctions. Apply this guidance
to collection elements and function signatures as well as fields.

## Put concepts where they belong

Search for existing definitions before adding a type. Group related model
entities coherently: for example, declarations and conditions should have a
shared conceptual home rather than being split arbitrarily between orchestration
and claim extraction. Keep one authoritative definition per concept within a
view. Move its conditions and update references when moving a definition.

Different models may intentionally describe the same concept from different
perspectives; express their correspondence rather than erasing that distinction.
Separate foundational principles from operation and data definitions.

## Preserve the level of abstraction

`data` describes logical structure. Nested `data` expresses is-a relationships;
it does not select a concrete implementation layout. A field need not become a
physical field in generated code. Keep representation, memoization, and other
implementation choices in their appropriate view or profile.

Doc-comments explain; named `assert`, `requires`, and `ensures` conditions state
obligations. A stated condition is not verified evidence. When implementation
exposes a design conflict, surface it; code generation must not alter Bloom files.

## Review and future lint candidates

- **Field-purpose-as-type:** does a type describe behavior or purpose without
  saying what data represents it? Move the explanation to a doc-comment and
  supply a data-shaped type, which can still be intent.
- **Scalar-domain-concept:** is a domain identity or quantity represented only
  by an undifferentiated scalar? Prefer a named type that carries its meaning.
- **Existing-type-reuse:** is a field using prose where an existing type fits?
- **Duplicate-concept:** are equivalent data definitions drifting within one view?
- **Lost-field-intent:** did a type rewrite discard useful documentation?

These checks require judgment; do not reduce them to a ban on intent strings.
When changing book content, run the book build. Distinguish documentation checks
from actual Bloom validation; the prototype parser may not support current syntax.
