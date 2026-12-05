# Kinds and flora

A **flora** extends Bloom with vocabulary for specifying a system. A project can use the Rust flora for code, the Mermaid flora for diagrams, and its own flora for concepts specific to the project. Building and providing your own flora is part of using Bloom: a workflow engine could define `workflow` and `step` declarations, with checks and presentation suited to those concepts.

Each declaration has a **kind**[^declaration-kind] supplied by a flora. In `struct Configuration`, the kind is `rust.struct` and the declaration’s name is `Configuration`. In `req config ''...''`, the core flora supplies the `spec-requirement` kind and the declaration’s name is `config`. A kind determines syntax, relationships, verification criteria, and how its declarations are presented.

A flora is a WebAssembly component, typically written in Rust. Bloom includes the [core flora](core.md) in every project. Authors select additional registry or local flora in [`Bloom.toml`](configuration-and-build.md). Flora use the same [component interface](component.md), so a project can add vocabulary without modifying the Bloom executable.

> **`A-declaration-kind`**: **Every declaration in a program has one kind**
> Property: A Bloom program consists of declarations. Each declaration has exactly one kind supplied by a flora. Several declarations may share a kind. Each declaration exposes an optional name determined by its kind.
> Authority: `R-flora-vocabulary`
> - Criterion `membership` [test]: Read a program with three distinct declarations, two of one kind and one of another. Enumerating the program yields exactly those declarations, each associated with its expected kind.
> - Criterion `optional-name` [test]: Ask `struct Character` for its name and obtain `Character`. Ask two anonymous flowcharts in the same function for their names and obtain no name for either. Enumerating the program still yields two distinct flowchart declarations.

> **`A-flora-kinds`**: **A WebAssembly flora supplies the syntax and verification vocabulary for its kinds**
> Property: A flora is a WebAssembly component that declares tags and kinds. For each kind it supplies a name, a list of references to declared tags, a grammar in Bloom’s JSON dialect, labeled links to other declarations, validation criteria, and presentation of declaration instances.
> Authority: `R-flora-vocabulary`; `R-declaration-presentation`
> - Criterion `core-flora` [test]: With no optional flora loaded, resolve `#code` to its declaration in the core flora. Load another flora and check that its kind can reference that same tag.
> - Criterion `grammar` [test]: Load a WebAssembly flora supplying two named kinds with distinct grammars. For each name, parse an example unique to that kind and check its expected syntax tree.
> - Criterion `tag-references` [test]: Give a kind one reference to a tag declared by its own flora and another to a tag declared by a second flora. Check that each resolves to its declaration and that a reference to an undeclared tag fails to resolve.
> - Criterion `links-and-criteria` [test]: Give the two kinds different link labels and criteria. For a declaration of each, check that Bloom obtains the labels and criteria specified for that kind.

> **`A-flora-grammar-dialect`**: **Flora components express item lists inline in their grammar JSON**
> Property: Every flora supplies each kind’s grammar through the common component interface as JSON in Bloom’s dialect of Tree-sitter’s `grammar.json`. A `SYMBOL` name beginning with `paragraphs[` denotes an item-list predicate. Bloom resolves its tag references against declared tags and binds the reference to a list of declaration paragraphs during composition. Ordinary symbol references and literal strings retain their Tree-sitter meaning.
> Authority: `D-flora-grammar-format`
> - Criterion `composition` [test]: Load independently built components through the same interface. In the first component’s grammar, use an item-list symbol for the core `code` tag. Parse a quoted intent and an item of a matching kind supplied by the second component in that position. Exclude a kind lacking the tag.
> - Criterion `symbol-scope` [test]: Compose a grammar containing an ordinary named rule, an item-list symbol, and a `STRING` whose value is the same spelling as that symbol. Parse examples exercising each position and check that the string matches its literal text.
> - Criterion `invalid-reference` [test]: Compose grammars with a malformed predicate and with a predicate referencing an undeclared tag. Check that composition reports the offending reference in each case.

> **`A-blossoming`**: **A kind can define how its declarations blossom into declarations of other kinds**
> Property: Blossoming applies the source kind's desugaring rule to an individual declaration to produce declarations of other kinds. A kind may omit the rule entirely. Bloom retains the source and every intermediate declaration and continues blossoming until it reaches a fixed point: applying the rules to the accumulated declarations adds no new declaration.
> Authority: `R-blossoming`
> - Criterion `blossom` [test]: Give a kind a rule that produces declarations of two other kinds. Apply the rule to two inputs with different contents and check the resulting kinds and contents against the expected declarations for each input.
> - Criterion `coexisting-forms` [test]: Let A blossom into B and C, and B into D. After both rules have run, inspect the same program and find all four declarations with their respective kinds and contents.
> - Criterion `fixed-point` [test]: Start with A alone and rules under which A yields B and B yields C. Run blossoming to completion and check that the declaration set is exactly A, B, and C. Run it again on that set and check that the set stays the same.
> - Criterion `synthetic-declaration` [test]: Have A blossom directly into a B declaration constructed without source text or a parse. Analyze B and run its criterion through the returned handle.
> - Criterion `optional-rule` [test]: Load a flora that supplies a kind with no blossom rule and parse a declaration of that kind.

> **`A-itemlist-context`**: **Every item list admits intent expressions and kinds matching its tag predicate**
> Property: A kind's grammar can reference the special nonterminal `paragraphs[P]`. The enclosing grammar supplies any surrounding punctuation. The list begins with a line ending, optionally preceded by horizontal whitespace and a `//` comment. The first content line establishes the list indentation. Each item can be a quoted intent expression or a declaration of any kind whose tags satisfy `P`, regardless of which flora supplies it. Intent expressions are admitted for every predicate. An item list can contain a Bloom directive whose selector narrows the kinds admitted by `P`.
> Authority: `R-cross-flora-contexts`
> - Criterion `cross-flora` [test]: Define `paragraphs[#rustitem]` in one flora. Parse a list containing an item from that flora and an item from another flora, both tagged `#rustitem`, using each kind's own syntax. In the same context, reject an otherwise well-formed item whose kind lacks the tag.
> - Criterion `intent-items` [test]: With no kind matching a list’s predicate, parse a quoted intent expression in that list. With a matching kind available, parse a list containing both an intent expression and a matching declaration.
> - Criterion `opening-line` [test]: With both LF and CRLF, parse the same first intent after a bare `{`, after `{` with trailing whitespace, and after `{ // }`. The brace in the comment leaves the list open. Reject an intent or closing `}` on the opening line outside a comment.
> - Criterion `list-extent` [test]: Embed the same two blank-line-separated intents between braces, between brackets, and after a colon. Leave the matching closer for the enclosing grammar in the first two cases. In the colon case, place a dedented declaration immediately after the second intent and read it outside the list.
> - Criterion `recursive-paragraphs` [test]: Give a function body two paragraphs, an intent containing a literal `}` and a tagged declaration with its own braced list. Check that the outer parse yields one function, the body yields two items, and the nested items are parsed under their own predicate. Report an error for a paragraph with zero or multiple applicable readings.
> - Criterion `item-list-directive` [test]: In the function body below, accept `steps.step` when it carries `#code` and report an error when it lacks that tag. After the closing `:::`, accept a bare item from a different flora tagged with `#code`.
> - Criterion `nested-predicates` [test]: For `paragraphs[all([#rustitem, any([#type, #value])])]`, admit kinds tagged with `#rustitem` and either inner tag. Reject a kind with only `#rustitem` and one with only `#type`.

For each kind, a flora provides:

- A **name** for the kind of declaration.
- A **list of tag references** that grammars can use to select this kind in an item list.
- A **grammar** in Bloom’s JSON dialect for its syntax.
- **Labeled links** that declarations of this kind can have to other declarations. The label expresses the relationship.
- **Validation criteria** for declarations of this kind. The flora author can define a criterion in Rust.
- **Presentation** of each declaration as Markdown or HTML, with any styles or scripts the surrounding page needs. [Presenting declarations](presentation.md) defines this interface.

For instance, the Rust flora supplies the grammar for a `struct` declaration, including the positions where an author can describe a field in prose. It also defines how that description affects verification.

## Building your own flora

Start with the declarations that authors need to write and the questions that verification should answer. Supply their grammars, instantiate declarations from Bloom’s selected parses, and implement analysis, checking, and presentation on those instances. The [component interface](component.md) defines the methods, and [flora builds](configuration-and-build.md#resolving-and-building-the-components) describes selecting and building a local Cargo package.

Tags let independently developed flora compose. A custom step kind can carry the core `#code` tag and appear inside a Rust function’s body without changing the Rust flora. Each flora can declare its own tags; kind references identify the flora that owns each tag.

## Blossoming

A kind can optionally define how its declarations *blossom*. To blossom a declaration is to desugar it into declarations of other kinds. The flora author defines the rule on the source kind, and the contents of an individual declaration determine what it blossoms into. A kind can supply both a blossom rule and its own [verification criteria](verification.md#verifying-blossoms).

## Item lists

Writing `paragraphs[P]` in a grammar introduces a context where declarations and quoted intent expressions can appear together. The enclosing grammar chooses the syntax. For example, it can use any of these sequences (shown in grammar notation):

```text
"{" paragraphs[P] "}"
"[" paragraphs[P] "]"
":" paragraphs[P]
```

Each sequence puts the first item on a fresh line. Horizontal whitespace and an optional `//` comment may precede the opening line ending (LF or CRLF). Skip blank lines and ordinary comment-only lines when establishing the baseline. A `///` doc comment belongs to its declaration and counts as content.

Apply the [paragraph rule](parsing.md#finding-declaration-paragraphs) at the list baseline. A blank line followed by content at the baseline separates sibling paragraphs. More deeply indented continuation lines stay with their paragraph. At a paragraph boundary a dedent ends the list even without a blank line, leaving that line for the enclosing grammar. A matching enclosing delimiter also ends the list, and the enclosing grammar consumes it. Delimiters and indentation inside an open nested group or multiline literal remain part of the current paragraph.

Each bare paragraph must be an intent or have exactly one complete reading among the kinds selected by `P`. A declaration can contain another such block with its own predicate. The predicate forms compose recursively.

```text
P = #id       // the kind has this tag
  | any([P])  // at least one predicate in the list matches
  | all([P])  // every predicate in the list matches
```

For example, the Rust flora could declare `#rustitem` and use `paragraphs[#rustitem]` for the contents of a module. A second flora could supply a new kind and list the Rust flora's `#rustitem` tag on it. Both references identify the same tag declaration, so the module accepts items of that kind alongside Rust structs. For example, the proposed qualified spelling for the core flora’s `code` tag gives the JSON reference `{ "type": "SYMBOL", "name": "paragraphs[#core.code]" }`. The enclosing grammar can use this reference directly. Bloom supplies the rule when it composes the loaded flora.

A paragraph list also accepts the two [qualified Bloom directive forms](parsing.md#writing-declarations-in-markdown). For example, suppose `steps.step` carries `#code` and the Rust function body places `paragraphs[#code]` between braces.

```text
fn run() { // steps to execute
    :::{bloom} steps.step
    step prepare
    :::
}
```

The closing `:::` ends the selection of `steps.step`. The closing `}` ends the function body. The rule against nesting directives also applies here, so this example can appear as a bare declaration in a `.bloom` file.

[^declaration-kind]: Here, “kind” means a kind of declaration; it does not refer to Haskell’s kinds or higher-kinded types (HKT).
