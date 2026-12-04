# Roadmap

We are identifying the components and their dependencies before choosing a build
sequence. The [vision](./vision.md) describes the intended functionality. This
chapter records the current decomposition and a candidate starting subset.
The [idea backlog](./backlog.md) retains deferred design ideas separately from
the components and starting subset described here.

## Models under design

Two separate Bloom source roots explore the separation between behavioral concepts
and implementation choices:

- `bloom/core/` is the proposed `core` model. Its modules describe inputs, analysis,
  shared model data, claims, evidence, shared operations, presentation, and interfaces without
  selecting an incremental engine.
- `bloom/incremental/` is the proposed `incremental` model. Its `queries` module
  describes demand-driven evaluation using Salsa and correspondence to core operations.

The planned `Bloom.toml` workspace lists models and Rust sources, either explicitly
or populated by discovery from `.`. Discovery recognizes `Model.toml` as a
model marker and `Cargo.toml` as a Rust crate or Cargo workspace marker. The roots
above remain draft conventions: we have not yet defined the manifest schemas or
created those manifests. Cross-model concept links are currently described with intent;
formal anchor syntax and resolution remain open. The `bloom/principles.bloom`
module contains the foundational design conditions. Shared model entities live
in `bloom/core/model.bloom`, evidence data in `bloom/core/evidence.bloom`, and
high-level elaboration and generation operations in `bloom/bloom.bloom`. The premature system-wide
pipeline draft has been replaced by these focused models.

The draft `bloom/prelude.bloom` defines common language types. Workspace entries
and loaded inputs use named data and collections where those concepts have been
defined. Source references currently distinguish whole files and line ranges;
predicated types will contribute further verification obligations.

## Whiteboard translated into Bloom

The whiteboard provides the component map. Its current source counterparts are:

| Whiteboard element | Bloom module |
|---|---|
| Workspace configuration and discovery; Bloom models, evidence files, Rust sources, and tests | `core/inputs.bloom` |
| Models, modules, declarations, conditions, concepts, and attribution | `core/model.bloom` |
| Authored syntax, source correspondence, intent, and recovery | `core/syntax.bloom` |
| Parsing results, path resolution, and verification checks | `core/analysis.bloom` |
| Claim extraction and links to implementation | `core/claims.bloom` |
| Evidence inputs, conclusions, rationale, and CI enforcement | `core/evidence.bloom` |
| Check branches, search, and tentative slicing | `core/operations.bloom` |
| Rendering with correlated evidence and the live view | `core/presentation.bloom` |
| Language server, VS Code, MCP, mdBook, and web serving | `core/interfaces.bloom` |
| Lazy evaluation and memoization as an implementation choice | `incremental/queries.bloom` |

These modules describe proposed responsibilities, not one process or package per
interface. Slicing and the MCP-to-live-view relationship remain intentionally
open. Later named diagrams can show the expected flows and link their steps to
these operations; this draft does not yet fix those flow diagrams.

## Technical components and dependencies

| Component | Responsibility and dependencies |
|---|---|
| Workspace and source tracking | Read or populate Bloom.toml, honor explicit model and Rust entries, discover manifests, and expose selected input identities and revisions. |
| Parser and syntax representation | Preserve structure, intent, attribution, diagrams, and source locations; tolerate incomplete input. |
| Resolution and concept correspondence | Resolve paths, imports, module context, generic parameters, and cross-model links using syntax and model identities. |
| Deterministic analysis | Check structure, expression types, and lightweight borrowing; compare mechanically meaningful linked design points. Uses resolution. |
| Claim extraction | Enumerate named conditions and built-in declaration obligations, each with an identifier and description. Uses declarations and relevant concept links. |
| Implementation correspondence | Locate Rust/test markers and associate source regions with Bloom entities. Uses resolved entity identities. |
| Evidence records and gathering | Record assessments or explicit deferral citations with inputs, method, rationale, actor, and outcome. Uses claims and relevant source correspondence. |
| Deterministic evidence enforcement | Check coverage for all claims, recorded dependencies, and outcomes. Produces a continuation decision without repeating agent assessments. |
| Incremental realization | Evaluate required dependencies lazily and reuse applicable answers. Salsa is the current choice, described separately from core behavior. |
| Presentation and navigation | Render Bloom, diagrams, links, and correlated evidence for VS Code, HTML, mdBook, and live browsing. Uses shared source and semantic information. |
| Agent-facing operations | Expose search, resolution, claim discovery, and possibly slicing through MCP; use ACP for conversation and teaching. Uses the same operations as other interfaces. |

Generation, coding profiles, and proposal review will consume these capabilities;
their interfaces remain to be designed. This table identifies responsibilities,
not a commitment to one package or service per row.

## Claims, evidence, and live analysis

Every claim requires evidence. A named condition contributes its `main` claim;
a declaration can contribute multiple built-in claims. Representation claims must
allow conceptual fields to be implemented through accessors, arenas, or other
layouts unless the design explicitly fixes a representation.

An explicit source citation of TODO, unimplemented, or out-of-scope work can serve
as evidence accounting for a deferred claim. The report keeps its unresolved
status visible while providing a binary decision about continuation. Missing or
stale evidence is not an implicit deferral.

Live deterministic checks are distinct from durable evidence. Parsing and type
checking can be computed directly; we need not persist every intermediate result.
A validation fact exposed as a claim still requires evidence. CI checks evidence
presence and applicability without re-running nondeterministic assessment. It may
also run deterministic Bloom consistency checks directly.

Salsa is the current direction for lazy incremental queries. The separate model
lets us revise that implementation choice without rewriting the core contracts.
Persistent caching beyond this can wait until needed.

## Candidate starting subset

The first useful path remains loading Bloom and reporting internal inconsistencies:
model inputs, parsing, resolution, expression type checking, and modest borrow
checking, initially exposed through a CLI. Before implementation, work through
concrete examples to define type rules, module context, and how unresolved intent
affects conclusions. Design only the incremental queries needed for those questions.

Alongside that work, a small claim-extraction and evidence example can test the
proposed identifiers and explicit deferrals without requiring the full editor,
renderer, or agent workflow. We have not yet committed to building that path in
parallel with the validator.

## Decisions still needed

- Workspace and model manifest schemas, discovery traversal and population behavior,
  Cargo workspace membership, and formal cross-model anchor syntax.
- Declaration identity, built-in subclaim names, and identities for unnamed conditions.
- Type rules, lightweight borrowing, and resolution through intent.
- Evidence format, dependency granularity, source snapshots, and marker extent.
- Which deferral outcomes permit continuation and how conflicting evidence is handled.
- How a persisted deterministic check relates to its current live result.
- The smallest useful search/slice operations and the common interface for LSP and MCP.

The Bloom files are provisional design inputs. The existing parser does not yet
validate them, and this draft has not generated evidence for its own claims.
