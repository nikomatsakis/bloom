# Vision

Bloom supports a continuing design conversation between humans and agents. Its
tools help people express intent, discover conflicts, inspect implementations,
and learn how a system works. The [design principles](./principles.md) guide all
of these capabilities. This chapter describes intended tooling, not functionality
already implemented.

## Models and shared infrastructure

A `Bloom.toml` defines a workspace, listing its Bloom models and associated Rust
sources. Users can specify models and Rust crates explicitly. The listing can
also be populated by discovery starting from `.`: directories containing
`Model.toml` identify Bloom models, and those containing `Cargo.toml`
identify Rust crates or Cargo workspaces. TOML schemas, traversal options, and
when discovery writes the configuration remain to be designed.

A model is one top-level view of a system, loosely corresponding to a Rust crate.
Its directory contains `Model.toml` with model metadata and the `.bloom` files.
Files define its modules, and modules and
declarations form addressable paths. Multiple models can describe different views
of the same system, connected by shared concept anchors. Named conditions, fields,
functions, and diagrams must be addressable alongside types.

The compiler, editor, renderer, and agent integration should share source
locations, identities, and analysis results. Their concrete interfaces will be
designed in Bloom as each capability is developed.

## Incremental parser and validator

The first capability loads Bloom files and reports internal inconsistencies.
The current implementation direction uses Salsa to answer questions lazily and
reuse applicable analysis. This choice belongs to a separate incremental model;
the core operations describe their behavior without depending on that choice.

It parses structure, resolves names, checks generic parameters and expressions,
and performs lightweight borrow checking. It does not aim to reproduce a full
borrow checker. The type system and exact access checks remain to be designed;
Dada-style access is the current, revisable choice.

Intent is a legitimate part of the model. Analysis must distinguish invalid
structure from unresolved intent, and a well-formed condition from a proven one.
Diagnostics should identify relevant source locations and remain useful while
files are incomplete. Diagram syntax and explicit links also need validation.

## VS Code authoring

The editor provides highlighting, diagnostics, navigation, and diagram rendering.
Readers can hide or reveal intent and attribution while the text retains both.
Hidden information should remain discoverable, and conflicts involving it should
remain visible. Attribution must distinguish human and agent identities and,
eventually, proposal, confirmation, and assessment.

## Correspondence and deterministic evidence checking

A correspondence index connects models, source code, and tests. An initial Rust
marker could look like:

```text
// {bloom}compiler.symbols.Symbol.name
```

Markers can identify fields and named conditions as well as larger declarations.
Their exact scope and relationship to shared concept anchors need design. A link
establishes correspondence, not conformance or an automatic evidence requirement.

Every claim requires evidence. Explicit conditions contribute a `main` subclaim;
declarations also produce named built-in obligations. Identifiers take the form
`model.path.to.declaration:subclaim`, with names such as `field.foo.accessible`.
Implementation obligations describe conceptual guarantees rather than requiring
a particular physical layout.

The evidence checker extracts claims, finds their evidence, and reports missing
records or changed inputs. Evidence can explicitly cite a TODO, unimplemented,
or out-of-scope record in source. This permits acknowledged incompleteness without
treating missing evidence as a deferral or presenting deferred claims as proven.
It also scans Rust source, when present, for implementation correspondence.
Evidence records the claim, inputs, method, justification, and conclusion.
Checking presence and freshness is deterministic; producing an agent assessment
is a separate operation. CI and builds enforce that evidence was gathered and
remains applicable without repeating nondeterministic assessments. Reports expose
a binary continuation signal separately from the assessment status. Fresh evidence
is not automatically proof of correctness. Deterministic Bloom validation can run
directly, without persisting evidence for every internal analysis result.

## Diagrams as design views

Named Mermaid flowcharts and sequence diagrams participate in the model. Code,
conditions, and other diagrams can refer to them. Individual nodes, participants,
and steps should be linkable to other entities. A condition can require behavior
to follow a diagram, with evidence recording what was checked. Rendering valid
Mermaid alone does not establish that correspondence.

## HTML, mdBook, and serving

Generate HTML from a set of Bloom documents for reading and embedding in mdBook.
Share rendering with `bloom serve`, including diagrams, cross-references, and
selectively revealed intent and attribution.

Serving should normally make an ACP-backed agent available when the necessary
binaries are found. Exact discovery and fallback behavior can be settled later;
a separate `--agent` flag is not a requirement. Users can ask questions and have
the agent teach using the Bloom models as reference. Explanations should link to
their sources and distinguish explicit design from inference.

## Elaboration and implementation

Agents can propose structure while retaining intent, assess claims, and produce
attributed evidence. Proposals, human confirmation, and checks are distinct facts
tied to the versions concerned.

Code generation realizes selected models and coding profiles as concrete code.
Facets can describe representation, memoization, or incremental computation
without obscuring behavioral logic. Generation must never alter Bloom files;
discovered design bugs or conflicts are brought to the human for resolution.
