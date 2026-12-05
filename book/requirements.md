# Requirements

> **`R-project-sources`**: **Authors choose where Bloom reads the project’s declarations**
> Statement: Accept standalone Bloom sources, Markdown sources, and Bloom sections in Rust `//` and `///` comments under configured source directories, interpreting each discovered file once using its nearest enclosing manifest. In standalone files, authors can mix bare declarations with directives selecting a flora or kind, add line comments, and document individual declarations. Use blank lines outside balanced groups and opaque literals to separate bare declaration paragraphs, keeping more deeply indented continuation lines with the paragraph they follow, in standalone files and in unqualified Bloom sections in Markdown or Rust comments. The unqualified opener is not permitted in standalone Bloom files. When a section names a flora or a kind, its selected grammar determines the declaration boundaries. Bloom sections cannot nest.
> Source: The project layout centered on `Bloom.toml`.

> **`R-flora-build`**: **Projects can build and reproduce their own selection of flora**
> Statement: Let authors select registry flora and local workspace flora in `Bloom.toml`, including dependencies inherited from the outer workspace. Resolve the selection in a disposable mirror and share its resolution in `Bloom.lock`. Build authored local flora in their own Cargo workspace.
> Source: The Rust-first flora build design with a disposable Cargo workspace and a project-owned lockfile.

> **`R-bloom-entry-points`**: **Readers and agents can use Bloom in their existing workflows**
> Statement: Make Bloom available as an mdBook integration, an MCP server with installation guidance, and a command-line checker and evidence utility with guidance for agents. Provide a small Rust test adapter that locates or installs a compatible CLI and runs the same check.
> Source: The proposed `bloom` executable and the `habeas` evidence workflow.

> **`R-markdown-specification`**: **Authors can explain a design alongside the declarations that specify it**
> Statement: Let authors embed Bloom declarations in Markdown, with kind inference and an optional flora or kind selector. Preserve the distinction between explanatory prose and intent expressed inside a declaration.
> Source: The design of Markdown as Bloom’s authoring surface.

> **`R-flora-vocabulary`**: **Flora authors define the vocabulary of a specification**
> Statement: Bloom must let authors specify a system using declarations whose syntax, relationships, and validation criteria come from kinds supplied by flora plugins. Every program has access to the core flora, its named requirements, and its `#code` tag. Authors can provide their own flora without changing the Bloom executable.
> Source: Bloom's design as a metastructure for specification, with declaration vocabularies defined by WebAssembly components.

> **`R-blossoming`**: **Flora authors can express one kind in terms of others**
> Statement: Let a flora author define a desugaring for any kind that needs one while leaving other kinds usable on their own. Preserve all forms together so the criteria of each kind can be checked on its own declarations.
> Source: The Bloom design choice that blossoming is an optional capability of a kind.

> **`R-cross-flora-contexts`**: **Flora authors can open a grammar context to declarations from other flora**
> Statement: A flora author can describe which kinds fit an item list by their tags. Another flora can contribute a matching kind without an edit to the enclosing grammar. Authors can write quoted intent in every item list regardless of its predicate.
> Source: The design of `paragraphs[P]` as a context shared across flora.

> **`R-verification-graph`**: **Bloom programs can be verified through trust-but-verify**
> Statement: Preserve each declaration, its relationships to other declarations, and its criteria when representing a program in trust-but-verify.
> Source: The choice of [trust-but-verify](https://crates.io/crates/trust-but-verify) as Bloom's verification library and its node, labeled-edge, and criterion model.

> **`R-rust-declaration-intent`**: **Authors can specify Rust declarations at mixed levels of detail**
> Statement: Let authors use Rust declaration syntax for the structure they know and intention expressions for details they want to describe in words. Function bodies admit both intent expressions and items tagged with the core flora’s `#code`.
> Source: The Rust flora design for combining top-level Rust declarations with natural-language specification.

> **`R-field-coverage`**: **Authors control whether a struct specification is exhaustive**
> Statement: Account for every implementation field by default. Allow authors to admit extra implementation fields with an explicit trailing `..`.
> Source: The `Character` design discussion, where adding a cached hash raised the question of which fields the specification covers.

> **`R-specification-latitude`**: **Authors can constrain a system without specifying every detail**
> Statement: Let declarations combine precise structure and prose, preserving the choices they leave open. Verify the properties expressed by each kind, including its explicit coverage rules, rather than inventing a fully specified implementation.
> Source: The introductory `Configuration` example and the distinction between a specification and the artifacts it constrains.

> **`R-core-requirements`**: **Every project can state named requirements in Markdown**
> Statement: Supply a core declaration kind written `req name intent`, with a Markdown body and a verification obligation. Keep the named declaration distinct from the intent expression used as its body or within other declarations.
> Source: The choice of `req config ''...''` for the introductory requirement, reusing intent delimiters instead of introducing another fence.

> **`R-verification-workflow`**: **Authors can establish and revisit declaration obligations through evidence**
> Statement: Distinguish declarations, their criteria, candidate evidence, and assessed results. Let authors review evidence files with their project, author evidence explicitly, and check its applicability to current declarations and subjects. A failed or inconclusive obligation prevents a successful program check; writing declarations or evidence alone cannot establish satisfaction.
> Source: The spec-driven development walkthrough, trust-but-verify evidence workflow, and CLI/test-suite integration.

> **`R-declaration-presentation`**: **Readers can view declarations in their surrounding documents**
> Statement: Let each declaration kind present its instances as Markdown or HTML and declare needed styles and scripts. Hosts must compose those presentations into pages with shared resources and per-occurrence initialization, or report incompatibility. Rendering must work independently of verification evidence and results.
> Source: Embedding Bloom declarations in mdBook, including diagrams that require page-level resources.

## Design decisions

> **`D-flora-grammar-format`**: **Exchange kind grammars as Bloom-defined JSON**
> Choice: Use Tree-sitter’s `grammar.json` as the base syntax and reserve the `paragraphs[` prefix in symbol references for Bloom predicates. Bloom owns the dialect and lowers these references when composing grammars.
> Requirements: `R-flora-vocabulary`; `R-cross-flora-contexts`
> Rationale: A flora author can express a context at its use site. The component can transmit a single grammar value before it knows which other flora will supply matching items.
> Alternatives:
> - A side table pairs placeholder rule names with separately encoded predicates. Authors or tooling would need to keep the two in sync.
> Reconsider when: A new composition feature cannot be expressed unambiguously through a reserved symbol reference.

> **`D-presentation-resources`**: **Separate declaration content from page resources and initialization**
> Choice: Present declaration instances through a requested-format operation that returns a content fragment, keyed resource definitions, and optional per-occurrence initialization. The host assigns occurrence IDs, deduplicates equal resource definitions, rejects conflicts, orders dependencies, and assembles the page. The operation has no verification context.
> Requirements: `R-declaration-presentation`
> Rationale: Multiple diagrams can share a library while initializing distinct DOM roots. Host assembly can support Markdown and HTML targets without making every flora own the surrounding document or run verification.
> Alternatives:
> - Return a complete HTML document for each declaration. This does not compose into an existing chapter.
> - Embed all styles and scripts in every fragment. This duplicates shared libraries and hides version conflicts and initialization ordering from the host.
> Reconsider when: A supported target needs presentation resources that the fragment/resource/initialization split cannot express.
