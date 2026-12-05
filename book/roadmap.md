# Bloom authoring and verification

**Roadmap identifier:** `bloom-authoring`

## Goal

An author can write a named requirement or a structured declaration, inspect and check its evidence through the CLI and a Rust test, and present the declaration in an mdBook.

The Book defines that system in the present tense. This roadmap records the implementation work and evidence needed to realize it. The repository contains design chapters and the component interface draft; these milestones have no recorded implementation evidence. All milestones below are Proposed, not assigned implementation work.

## Milestone 1. Read project declarations {#bloom-sources}

**Identifier:** `bloom-sources`

**Outcome:** A project can select flora and discover declarations in Bloom files, Markdown, and Rust comments, preserving their kinds, names, bodies, and source locations.

**Status:** Proposed

**Dependencies:** Agree on an implementation scope and Rust workspace layout. Reconcile the parse snapshot schema, component ownership, and grammar composition boundary described in the design discussions.

**Design basis:** [Parsing](parsing.md), [Core requirements](core.md), [Kinds and flora](flora.md), [Configuration and build](configuration-and-build.md), and [Component interface](component.md).

**Tasks**

- [ ] Implement configuration, registry/local flora builds, and lockfile synchronization.
- [ ] Read `.bloom`, `.md`, and `.rs` sources with nearest-manifest ownership and exclusions.
- [ ] Implement paragraph grouping, selectors, Rust comment extraction, and source mapping.
- [ ] Instantiate named core requirements and representative Rust declarations through the component interface.

### Completion criteria

#### Source forms and selection {#bloom-sources-source-forms}

Equivalent declarations in all supported source forms have the same meanings, with the expected manifest ownership and source diagnostics.

- **Anchor coverage:** [A-project-configuration](configuration-and-build.md#A-project-configuration) · `manifest`, `discovery-schema`, `flora-requirements`, `workspace-flora` — Full; [A-project-sources](configuration-and-build.md#A-project-sources) · `discovery`, `source-forms`, `nested-ownership`, `excluded-files` — Full; [A-declaration-paragraph](parsing.md#A-declaration-paragraph) · `extent`, `indented-continuation`, `balance`, `comment-extent`, `literal-extent`, `unique-reading`, `unqualified-section` — Full; [A-standalone-declarations](parsing.md#A-standalone-declarations) · `mixed-declarations`, `comments`, `rust-attribute` — Full; [A-markdown-declarations](parsing.md#A-markdown-declarations) · `selector-scope`, `sequence`, `nested-directive`, `surrounding-prose` — Full; [A-rust-comment-declarations](parsing.md#A-rust-comment-declarations) · `comment-forms`, `body-preservation`, `lexical-scope`, `section-boundary`, `source-location` — Full; [A-core-requirement](core.md#A-core-requirement) · `named-body`, `markdown-extent`, `declaration-boundary` — Full.
- **Evidence:** Pending. No parser or source-discovery results recorded.

#### Flora selection and instantiation {#bloom-sources-flora}

Selected local and registry flora build reproducibly and provide the vocabulary needed to instantiate authored declarations.

- **Anchor coverage:** [A-local-flora-paths](configuration-and-build.md#A-local-flora-paths) · `path-base`, `invalid-path` — Full; [A-flora-mirror](configuration-and-build.md#A-flora-mirror) · `generated-workspace`, `dependency-copy` — Full; [A-flora-build](configuration-and-build.md#A-flora-build) · `resolution`, `component-per-flora`, `independent-build` — Full; [A-flora-lock](configuration-and-build.md#A-flora-lock) · `first-build`, `restore`, `resynchronize` — Full; [A-declaration-kind](flora.md#A-declaration-kind) · `membership`, `optional-name` — Full; [A-flora-kinds](flora.md#A-flora-kinds) · `core-flora`, `grammar`, `tag-references`, `links-and-criteria` — Full; [A-flora-grammar-dialect](flora.md#A-flora-grammar-dialect) · `composition`, `symbol-scope`, `invalid-reference` — Full; [A-flora-component](component.md#A-flora-component) · `discovery`, `parsed-instance` — Full.
- **Evidence:** Pending. No build, component, or grammar-composition results recorded.

## Milestone 2. Check obligations with reviewable evidence {#bloom-evidence}

**Identifier:** `bloom-evidence`

**Outcome:** The introductory requirement workflow distinguishes declarations, candidate evidence, and checked results, and detects a violated obligation after implementation changes.

**Status:** Proposed

**Dependencies:** `bloom-sources`. Agree on the trust-but-verify integration, evidence representation and applicability rules, and host validation-context operations. Resolve how multiple Rust prose criteria share one [field assignment](verifying-character.md#assigning-fields-and-assessing-intent).

**Design basis:** [Introduction](program.md), [Verification](verification.md), [Core requirements](core.md), [Rust verification](verifying-character.md), and [CLI](cli.md).

**Tasks**

- [ ] Map declarations, relationships, and criteria into the verification graph.
- [ ] Implement evidence status and explicit candidate authoring with reviewable project files.
- [ ] Implement `bloom check`, current-subject assessment, and non-success diagnostics.
- [ ] Demonstrate a passing persistence requirement, then remove its storage write and detect the failure.
- [ ] Demonstrate alternative representations and explicit field coverage for the Rust example.

### Completion criteria

#### Evidence and CLI workflow {#bloom-evidence-workflow}

The introductory command sequence works end to end and cannot pass solely because a declaration or candidate evidence exists.

- **Anchor coverage:** [A-declaration-obligations](program.md#A-declaration-obligations) · `requirement-evidence`, `failed-obligation` — Full; [A-specification-latitude](program.md#A-specification-latitude) · `alternative-representations`, `explicit-coverage` — Full; [A-evidence-assessment](verification.md#A-evidence-assessment) · `unsupported-claim`, `changed-subject`, `changed-declaration`, `author-check-separation`, `scope` — Full; [A-cli-check](cli.md#A-cli-check) · `clean-project`, `exit-status`, `project-root` — Full; [A-core-requirement](core.md#A-core-requirement) · `assessment` — Full; [A-bloom-entry-points](cli.md#A-bloom-entry-points) · `evidence` — Full; [A-declaration-graph](verification.md#A-declaration-graph) · `nodes`, `labeled-edges`, `criteria` — Full; [A-flora-component](component.md#A-flora-component) · `check-context`, `enclosing-outlines` — Full.
- **Evidence:** Pending. No evidence-authoring or verification results recorded.

## Milestone 3. Check from a Rust test {#bloom-test-integration}

**Identifier:** `bloom-test-integration`

**Outcome:** `bloom_test::check()` runs the same checker as the CLI and integrates its failures with `cargo test`, including on machines without a preinstalled CLI.

**Status:** Proposed

**Dependencies:** `bloom-evidence`. Choose the CLI release source, supported platforms, managed cache layout, and crate-to-CLI version mapping before implementing installation.

**Design basis:** [Rust test adapter](cli.md#checking-from-a-rust-test) and [development workflow](program.md#A-development-workflow).

**Tasks**

- [ ] Implement package-relative project selection and CLI invocation.
- [ ] Locate or install the exact required CLI without replacing user-installed tools.
- [ ] Handle concurrent installation and preserve installation/check diagnostics in test failures.
- [ ] Exercise the introductory integration test with passing, failing, and offline cases.

### Completion criteria

#### Equivalent tests and commands {#bloom-test-integration-equivalence}

The same project and CLI version produce equivalent outcomes through the command line and Cargo tests, without authoring evidence during either check.

- **Anchor coverage:** [A-development-workflow](program.md#A-development-workflow) · `equivalent-results`, `check-preserves-evidence` — Full; [A-rust-test-adapter](cli.md#A-rust-test-adapter) · `existing-tool`, `missing-tool`, `wrong-version`, `failures`, `concurrent-install`, `workspace-project` — Full.
- **Evidence:** Pending. No adapter or installer results recorded.

## Milestone 4. Present declarations in a book {#bloom-presentation}

**Identifier:** `bloom-presentation`

**Outcome:** An mdBook chapter displays requirements and diagrams with their shared resources and separate initialization, without requiring a verification run.

**Status:** Proposed

**Dependencies:** `bloom-sources`; verification implementation is not a prerequisite. Prototype the mdBook transport for resource definitions and occurrence boundaries through HTML rendering. Agree on the adapter setup exposed to book authors before expanding the integration tutorial.

**Design basis:** [Presentation](presentation.md), [Component interface](component.md), and the [presentation discussion](design-documents/reading-and-checking.md#showing-declarations-in-a-book).

**Tasks**

- [ ] Implement the component `present` operation and Markdown/HTML results.
- [ ] Implement resource validation, deduplication, ordering, and occurrence initialization.
- [ ] Connect declaration expansion and final page assembly in the mdBook adapter.
- [ ] Verify a mixed requirement/diagram chapter, including conflicts, rebuilds, and load failures.

### Completion criteria

#### Complete page composition {#bloom-presentation-page}

The rendered book preserves surrounding prose and declaration content, loads shared dependencies once per page, and initializes each diagram in its own root.

- **Anchor coverage:** [A-declaration-presentation](presentation.md#A-declaration-presentation) · `formats`, `without-verification`, `instance-content` — Full; [A-presentation-resources](presentation.md#A-presentation-resources) · `shared-library`, `conflicting-definition`, `dependency-order`, `unsupported-resource`, `load-failure` — Full; [A-mdbook-presentation](presentation.md#A-mdbook-presentation) · `mixed-chapter`, `rebuild`, `unsupported-target` — Full; [A-core-requirement](core.md#A-core-requirement) · `presentation` — Full; [A-bloom-entry-points](cli.md#A-bloom-entry-points) · `mdbook` — Full.
- **Evidence:** Pending. No Bloom presentation runtime or mdBook adapter results recorded. Building this specification with Anchor Book checks its documents, not these criteria.

## Further work

These milestones focus on the introductory author workflow. Full cross-flora item-list composition (`A-itemlist-context`), blossoming (`A-blossoming` and `A-declaration-graph` criterion `verify-every-form`), the breadth of Rust/Mermaid/WIT kind verification, and MCP/agent entry points remain to be scoped into later milestones. Their existing design obligations are retained. Parsing and presentation prototypes must not claim those areas complete from a representative example.
