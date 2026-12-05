# Composing flora and specifying Bloom in Bloom

A Bloom declaration describes one thing. Its kind gives it a grammar, labeled links, and validation criteria. The flora packages that vocabulary as a WebAssembly component, typically authored in Rust. This split lets two declarations in the same program speak different specification languages and still become nodes in the same trust-but-verify graph.

A Rust function with a flowchart in its body motivated a way for one flora to admit syntax supplied by another. Naming all possible kinds in the Rust grammar would make the Rust flora depend on each extension. Instead, a flora declares a tag, a kind references it, and an item list admits kinds whose tags satisfy its predicate. `any` and `all` compose predicates. The always-available core flora declares `#code`, so a function body can use that tag before it knows which optional flora the author will select. Quoted intent fits every item list, even if no available kind matches. The Mermaid flora contributes flowchart and sequence diagram kinds. The function example specifically needs its flowchart to carry `#code`.

We considered a dedicated grammar data structure at the component boundary. Grammar rules and tag predicates both have recursive structure. We also tried describing item lists in a table alongside the grammar, which meant a flora author had to keep each placeholder consistent with its table entry. The design instead carries a JSON grammar with a reserved symbol name such as `paragraphs[#core.code]` at the point of use. This leaves composition and lowering to Bloom. The [WIT draft](../component.md#wit-draft) gives tags a record so metadata can grow, gives kinds resources so they can supply methods, and lends a host-owned `check-context` to each check. The host operations on that handle are still open.

Blossoming arose from wanting to express one kind through others. A source declaration can have verification criteria of its own. Discarding the source after expanding it would lose those checks. If A produces B and C, and B produces D, all four forms coexist and each is checked on its own terms. Expansion reaches a fixed point when another application adds no declarations.

The `wasm.wit` kind makes Bloom itself an interesting subject for specification. In the [self-description example](../wasm.md#bloom-describing-bloom), a named `wit flora-contract` declaration can require the `check-context` resource and leave details as intent. An annotation identifies the corresponding `.wit` file. Its exact spelling is illustrative. A possible Anchor Book flora goes one step further: an anchor could be a declaration whose authority references become graph edges. How its criteria would participate in verification is still open.

## Asking a declaration for its name

In `struct Character`, the kind is `rust.struct` and the declaration name is `Character`. In a function containing two anonymous `flowchart { … }` declarations, both diagrams have the same kind and enclosing implementation outline. Each diagram still has its own graph node. This is why the declaration resource exposes `name()` as optional and the kind supplies the answer from its syntax.

Bloom supplies the successful parse when it asks the selected kind to instantiate a declaration. In a section with two adjacent structs, each instance gets the subtree for its own struct. The draft exposes that subtree through a host-backed `parse` resource. The flora owns the handle and can call `tree-json()` to obtain the snapshot. It can retain the handle or extract what it needs during instantiation. Bloom retains the returned declaration handle and calls `analyze`, `check`, `present`, and `blossom` on that instance. This makes the same parsed syntax available across calls while each verification still gets its own outline stack and host context.

Blossoming returns a list of owned declaration handles. A flora can construct a declaration directly from the information it has derived and implement its analysis and checks without generating source text or a parse tree. The `parse` resource belongs to the authored-input path. How one component obtains a synthetic instance implemented by another component, and how Bloom recognizes equivalent products across expansions for the fixed-point check, remain open interface questions.

### A Rust library for flora authors

Consider a Rust flora author implementing `struct`. They want to read the name field and iterate over field declarations, then retain the information their verifier needs. A Bloom library can fetch the JSON once, retain it inside the flora, and expose local accessors for the nodes, fields, and source text. This reuses the exact subtree that led Bloom to select `rust.struct`.

Another possibility is for the library to run Tree-sitter inside the flora. Bloom could offer a paragraph to candidate components and each could return a declaration handle for a complete match. The winning component could retain its native tree and borrow nodes from it during analysis or verification. If Bloom had already parsed the same input to select the kind, this approach would parse it twice. Moving candidate parsing into the flora raises two questions to revisit: how a grammar recognizes the extent of `paragraphs[P]` while Bloom selects its nested items across flora, and how a qualified section returns a sequence of declarations. The draft currently uses the host-owned parse.

### Passing the selected parse to a flora

In options A through C, each kind supplies a grammar and Bloom parses the input to find a match. The choice is what the winning kind receives when Bloom calls `instantiate`.

| Option | Handoff | Consequence for the flora author |
| --- | --- | --- |
| A. Reparse the source | Bloom sends the original text. | The flora can use a native Tree-sitter node. It must be able to reproduce Bloom’s selected parse, including how the grammar treats paragraph lists. |
| B. Serialize the tree | Bloom sends a snapshot of the selected declaration in a Bloom-defined format, such as JSON. | An SDK can expose node, field, and source access over the snapshot. Bloom can store that same value in a parse cache and supply it directly on a cache hit. |
| C. Expose resource handles | Bloom sends a root node handle and serves requests for fields, children, and text. | The flora traverses the host’s tree on demand. The handles refer to a live host instance, so a persistent cache needs its own representation. |
| D. Use native Rust flora | Bloom and the flora call each other in Rust. | They can share native tree types. The build must arrange for the project’s selected flora crates to be available to the executable. |

The cache gives B a reason beyond performance. A saved declaration becomes a fixture that a flora author can feed directly to `instantiate`. For example, both a fresh and a cached `Character` should yield the same name and criteria. The same cached flowchart syntax could be instantiated inside two functions and receive a different enclosing outline stack at each check.

For a parse of a Bloom paragraph, byte zero is the start of that paragraph. Store its UTF-8 source once. Each node’s half-open span `[start, end)` indexes those bytes. The spans are parse results. Bloom tracks the paragraph’s current file offset separately from the parse cache key. Inserting prose above an unchanged paragraph in Markdown can therefore reuse the same parse. To display a diagnostic, add the paragraph’s current file offset to each endpoint of the node’s span.

The WIT draft uses B through `parse.tree-json()`. The proposed snapshot stores source text once and describes each node by kind, named status, half-open byte span, and ordered children with optional field names. Schema versioning and cache invalidation across grammar changes remain open.

A future Bloom daemon could retain parse results across commands, possibly using Salsa for incremental computation. Both ideas remain open.

## Enclosing outlines during verification

Consider identical Mermaid flowcharts inside Rust functions `equip` and `unequip`. When Bloom asks the Mermaid kind to verify either diagram, it supplies a stack of trust-but-verify outline IDs contributed by enclosing declarations. The Rust function contributes the ID of its implementation. The flowchart can use that ID to locate the function whose paths it should inspect. If an enclosing module also supplies an ID, the function is the last entry in `[module, function]`. The sibling function’s ID belongs only to checks within that sibling.

A standalone diagram can receive an empty stack. A flowchart verifier that needs an implementation target may return an error explaining that it needs an enclosing outline. Other kinds may verify successfully with an empty stack. Tags such as `#code` still select eligible kinds in the grammar. The enclosing outlines reach the verifier independently of those tags.

The `check` signature accepts `list<outline-id>`. Each ID pairs a file path with a selector. The selector is a list of steps from the file root to the item. Each step selects one child by kind, label, and optional ordinal. A label can contain name parts or an identity hash. An empty selector identifies the file root. An empty enclosing stack means no enclosing declaration supplied an ID.

Bloom exposes these steps because a flora may need to inspect an enclosing item, for example to find a step of kind `fn`. This lets the flora read the kind and name directly without parsing selector syntax or decoding escaped names. The host handles conversion to trust-but-verify’s address format. In trust-but-verify 0.1.0, `OutlineData::new` checks the selector syntax and stores the supplied string. Conversion from Bloom’s structured form still has to enforce the library’s value constraints, including positive ordinals.

For example, the `equip` function’s ID has path `src/inventory.rs` and two selector steps, `mod[inventory]` followed by `fn[equip]`. If only the function contributes context, the flowchart receives a stack containing that one ID. If the module also contributes context, its ID comes first in the stack, with the same path and a one-step selector `mod[inventory]`.

How an enclosing kind supplies its resolved outline to its children remains open. Passing the same stack to `blossom` is also under consideration.

## Presenting declaration instances

The same instance also presents its contents to document readers. `present` takes a format and a page-occurrence ID, without a verification context. Its fragment, resource definitions, and initializer let the host compose several declarations on one page. [From declarations to checks and presentation](reading-and-checking.md#showing-declarations-in-a-book) explains the resource and initialization split.

## Resulting records

- Requirements — [R-flora-vocabulary](../requirements.md#R-flora-vocabulary), [R-cross-flora-contexts](../requirements.md#R-cross-flora-contexts), [R-blossoming](../requirements.md#R-blossoming), [R-verification-graph](../requirements.md#R-verification-graph), [R-declaration-presentation](../requirements.md#R-declaration-presentation).
- Decisions — [D-flora-grammar-format](../requirements.md#D-flora-grammar-format), [D-presentation-resources](../requirements.md#D-presentation-resources).
- Anchors — [A-declaration-kind](../flora.md#A-declaration-kind), [A-flora-kinds](../flora.md#A-flora-kinds), [A-itemlist-context](../flora.md#A-itemlist-context), [A-flora-grammar-dialect](../flora.md#A-flora-grammar-dialect), [A-flora-component](../component.md#A-flora-component), [A-blossoming](../flora.md#A-blossoming), [A-declaration-graph](../verification.md#A-declaration-graph), [A-mermaid-kinds](../mermaid.md#A-mermaid-kinds), [A-wit-declaration](../wasm.md#A-wit-declaration).
