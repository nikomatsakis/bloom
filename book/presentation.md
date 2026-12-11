# Presenting declarations

A declaration can be shown as well as checked. A Rust declaration can appear as highlighted source, a requirement as its name and Markdown body, and a Mermaid flowchart as a diagram. The flora that defines the kind also defines how its instances are presented.

> **`A-declaration-presentation`**: **A declaration supplies a presentation independently of verification**
> Property: The host requests Markdown or HTML from a declaration instance, together with an identifier unique to this occurrence on the output page. The declaration returns a fragment in the requested format, any styles and scripts it requires, and optional initialization for that occurrence. Unsupported formats and rendering failures are explicit errors. Presentation neither runs verification nor represents an unchecked declaration as satisfied.
> Authority: `R-declaration-presentation`; `D-presentation-resources`
> - Criterion `formats` [test]: Request Markdown and HTML from a requirement and a structured declaration. Verify that each successful result has the requested format and expresses the instance’s content. Request a format a fixture flora does not support and obtain an unsupported-format error.
> - Criterion `without-verification` [test]: Present a declaration with no evidence and a `check` method that would fail if called. Render successfully without invoking that method or displaying a satisfied status.
> - Criterion `instance-content` [test]: Present two different declarations of the same kind and two occurrences of one declaration on a page. Preserve the appropriate content and assign distinct occurrence identifiers to all four placements.

> **`A-presentation-resources`**: **The host assembles page resources without duplication or conflicting definitions**
> Property: The host collects dependencies separately from declaration fragments. Equal definitions with the same resource key are included once per page. Unequal definitions under one key, missing dependencies, dependency cycles, and resources unsupported by the host cause explicit errors. The host loads prerequisites before dependents and initializes each occurrence after its DOM root and all required resources are ready.
> Authority: `R-declaration-presentation`; `D-presentation-resources`
> - Criterion `shared-library` [test]: Render two flowcharts requiring the same stylesheet and script definitions. Include each resource once and initialize both diagrams in their own roots. Reuse the same graph declaration twice and initialize both occurrences.
> - Criterion `conflicting-definition` [test]: Return one logical library key with different versions, URLs, or inline contents from two presentations. Report the key and both requesting declarations rather than choosing one definition by traversal order.
> - Criterion `dependency-order` [test]: Make an initializer depend on a script that depends on another script. Observe prerequisite completion before dependent execution and initializer execution. Reject a missing prerequisite and a cycle with diagnostics identifying their keys.
> - Criterion `unsupported-resource` [test]: Send a script-bearing result to a host that cannot execute scripts. Report the unsupported requirement instead of dropping it and claiming a complete presentation.
> - Criterion `load-failure` [test]: Fail a required script load or an instance initializer. Keep an explicit presentation failure visible for the affected occurrence; do not replace it with a blank successful diagram.

> **`A-mdbook-presentation`**: **Embedded declarations render in the surrounding book with their page dependencies**
> Property: The mdBook integration replaces each embedded Bloom section with its declarations’ presentations while preserving surrounding chapter content and order. For HTML books it requests Markdown, accepts embedded HTML fragments, and assembles the requested resources into the resulting page. It preserves per-occurrence identity through Markdown conversion. Named lists and their contributions identify their relationship and provide navigation in both directions. Rendering a book does not require verification evidence or author new evidence.
> Authority: `R-markdown-specification`; `R-declaration-presentation`; `R-bloom-entry-points`
> - Criterion `list-navigation` [test]: Render a named list and contributions in separate chapters. At each contribution, identify and link to its destination; at the list definition, link to its contributing passages. Preserve surrounding prose and ensure generated links resolve to the intended rendered occurrences without creating duplicate declaration identities.
> - Criterion `mixed-chapter` [test]: Build a chapter with prose, a requirement, and two flowcharts. Check the prose order, rendered requirement Markdown, diagram roots, and deduplicated resources in the resulting HTML. Observe both diagram initializations in a browser.
> - Criterion `rebuild` [test]: Rebuild after removing one diagram and then the last diagram using a resource. Keep only the remaining occurrence initially and remove unused resources on the final rebuild. Repeating a build does not accumulate resources or initializers.
> - Criterion `unsupported-target` [test]: Build for a target unable to include a required resource. Report the incompatible declaration and resource rather than silently emitting an incomplete rendering.

## Rendering an instance

The operation is `declaration.present(request)` in the [component interface](component.md#wit-draft). It belongs to the declaration instance because it needs that declaration’s contents. The kind supplies its implementation, just as it supplies `analyze` and `check`.

A request contains the output format and a host-assigned occurrence identifier. A response contains:

| Field | Meaning |
| --- | --- |
| Content | A Markdown or HTML fragment, tagged with its format. A successful response must match the request. |
| Resources | Stylesheet and script definitions needed by the page, each with a logical key and prerequisite keys. |
| Initialization | Optional JavaScript run once for this occurrence after resources are ready, with its DOM root available as `root`. |

Markdown can contain embedded HTML when the target supports it. The host checks the target’s capabilities; it does not silently discard HTML or dependencies. A plain Markdown consumer can accept a dependency-free Markdown result or report that the requested presentation cannot be delivered in that environment.

The host assigns a unique HTML-safe identifier to each occurrence, including repeated presentations of the same declaration. It wraps the final rendered fragment in a root carrying that identifier. A flora can derive subordinate IDs from it. This occurrence identity is separate from the declaration’s graph identity and from implementation outline IDs.

## Page resources and initialization

A resource definition has a logical key, a version string, a kind (`stylesheet` or `script`), a source (inline text or an absolute URL), and a list of prerequisite resource keys. Keys identify a library or stylesheet role, such as `mermaid/runtime`, across all flora contributing to the page. A version is part of the definition, not part of the key: requesting incompatible versions of one runtime is therefore a conflict.

Two definitions are equal when their version, kind, source, and prerequisites agree; prerequisite order is immaterial. Definitions with the same key must agree. A flora needing an isolated second runtime must use a distinct key and ensure its JavaScript and CSS do not interfere with the first. The host validates the full resource graph before publishing the page.

Stylesheets become page styles; scripts are classic JavaScript resources executed in dependency order. Inline text is data at the component boundary: the host emits it with appropriate HTML escaping or as a generated asset, preserving its contents. URL resources load from their declared absolute URLs. Direct filesystem access by the flora is not needed to return a presentation.

Initialization is the body of an async JavaScript function with one argument, `root`. The host calls it once for each newly mounted occurrence after the root exists and the resources have loaded. The flora scopes instance DOM updates to that root. Shared library setup belongs in a shared script, not in every initializer. Resource or initialization failures are reported with the responsible declaration occurrence.

For example, two flowcharts can return separate HTML diagram containers in their Markdown fragments and request the same Mermaid runtime. The host loads that runtime once and invokes two initializers, each receiving its own container root. A requirement returns Markdown and no resources or initializer.

Resources are executable capabilities of the selected flora. The host controls whether it can include them and where they are emitted. A static or restricted host can reject them; requesting Markdown does not by itself promise script-free output. A Markdown fallback, when supported by a flora, must still express the declaration rather than silently omitting its content.

## Integration with mdBook

`bloom mdbook` handles declaration expansion in chapter content. The mdBook integration also carries resource definitions and occurrence boundaries through to HTML page assembly. The Markdown preprocessor result alone is not a place to put page-global state: resource aggregation and root placement must survive the renderer’s Markdown conversion.

The adapter converts each Markdown fragment within its occurrence boundary, inserts the resulting root into the chapter, and places collected styles, scripts, and initialization in the page. It rebuilds this set from the current chapter on every build. Resources on one page do not imply that another page has loaded them.

The ordinary presentation shows the declaration. A host can separately compose it with a verification result or evidence links. Such a view must identify the assessment it shows and must not imply that rendering itself checked the declaration.
