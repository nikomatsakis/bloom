# What is a Bloom program?

Bloom is a metastructure for specification. A Bloom program is a set of *declarations*. A declaration (also called a *definition*) describes one thing in the specification. Each declaration has a *varietal* that determines how to read it, what links it can have to other declarations, and what criteria apply to it.

> **`A-declaration-varietal`**: **Every declaration in a program has one varietal**
> Property: A Bloom program consists of declarations. Each declaration has exactly one varietal supplied by a flora. Several declarations may share a varietal. Each declaration exposes an optional name determined by its varietal.
> Authority: `R-flora-vocabulary`
> - Criterion `membership` [test]: Read a program with three distinct declarations, two of one varietal and one of another. Enumerating the program yields exactly those declarations, each associated with its expected varietal.
> - Criterion `optional-name` [test]: Ask `struct Character` for its name and obtain `Character`. Ask two anonymous flowcharts in the same function for their names and obtain no name for either. Enumerating the program still yields two distinct flowchart declarations.

> **`A-declaration-paragraph`**: **Each declaration paragraph has a fixed extent and exactly one complete reading**
> Property: For bare declarations in a `.bloom` file and inside an unqualified `:::{bloom}` section in Markdown, Bloom groups declaration lines by the [outer grammar](#finding-declaration-paragraphs). End of input or the section’s closing `:::` ends the final paragraph. Each declaration paragraph must parse in full as one declaration of one applicable varietal.
> Authority: `R-project-sources`; `R-markdown-specification`
> - Criterion `extent` [test]: Place two one-line structs on adjacent lines and report extra input after the first declaration. Separate them with a blank line and obtain two declarations. Insert a blank line inside a nested delimiter group and keep the enclosing declaration together.
> - Criterion `indented-continuation` [test]: In the example below, keep `def method()` in the paragraph beginning with `class Bar:` across the blank line. Start a new paragraph at the following `fn foo()`. Indent the whole example uniformly and check that the same paragraph boundaries result.
> - Criterion `balance` [test]: Reject a mismatched closer such as `([)]`, a stray closer, and an unfinished group. Ignore delimiters inside the literal forms listed below and inside line comments. Preserve the original source for the varietal grammar.
> - Criterion `comment-extent` [test]: Open a group with `{ // } "` and close it on the next line. For each literal form that can contain `//`, place `//` inside the literal and the group's closing `}` after the literal on the same line. In every case, match the opening brace to the closing brace outside the comment or literal.
> - Criterion `literal-extent` [test]: Put a blank line and a stray brace in each multiline literal form. A shorter quote run or an insufficient raw-string hash terminator keeps the literal open. Report an unterminated literal at end of input. Recognize a character literal beside a lifetime without consuming the latter as a string.
> - Criterion `unique-reading` [test]: Accept a paragraph recognized in full by exactly one candidate. Report an error when none recognizes it and ambiguity when two flora recognize it. Narrow the same ambiguous paragraph to one of those flora and check its resulting varietal.
> - Criterion `unqualified-section` [test]: Repeat the adjacent-line and blank-line cases inside an unqualified section. In a second section, separate a Rust declaration and a Mermaid declaration by a blank line and infer the varietal of each independently.

For example, `Character` is a declaration. Its varietal is `struct`, supplied by the Rust flora. An author can read `Character` as a specification for a Rust struct because that flora defines what `struct` means.

Declarations can live in standalone `.bloom` files or in Markdown alongside the prose that explains them. [Bloom configuration and build](configuration-and-build.md) describes how both sources contribute to the same program.

## Finding declaration paragraphs

Bloom’s outer grammar groups `()`, `[]`, and `{}` in matching, properly nested pairs. Blank lines inside a group or a multiline literal belong to that group or literal. Elsewhere, after one or more blank lines, compare the next nonblank line with the first line of the current paragraph. A more deeply indented line continues that paragraph. A line at the same or lesser indentation starts a new one. A Bloom directive and its closing `:::` also form a group. Blank lines in its body are handled within the directive. A `:::` line inside a multiline literal remains part of the literal. The original text, including indentation, is passed to the varietal parser.

```text
#[derive(Foo)]
struct Bar {
    first: String,

    second: String,
}

struct Baz {}
```

The attribute and `Bar` occupy one paragraph. The blank line between fields is inside the struct’s braces. The blank line after the closing brace starts a new paragraph for `Baz`.

The outer grammar treats these forms as opaque while matching delimiters:

| Form | Example or closing rule |
| --- | --- |
| Double-quoted string | `"a \"}\" here"` (a backslash can escape a quote) |
| Rust character literal | `'{'` or `'\n'` |
| Long double-quoted string | Three or more double quotes, closed by a run of the same length |
| Rust-style raw string | `r##"a } and a single hash terminator: "#"##` |
| Inline verbatim text | A single backtick on each side |
| Verbatim block | Three or more backticks, closed by a run of the same length |
| Colon fence inside a braced group | A pair of lines containing `:::` as the first non-whitespace text, optionally followed by whitespace and a `//` comment |
| Intent | Two or more single quotes, closed by a run of the same length |

Outside a literal, `//` begins a comment that extends to the end of the line. This includes `///` doc comments. Bloom skips the comment text when matching delimiters, so a brace or quote in a comment has no effect on the next line. Inside any literal above, `//` is literal text. For example, in `{ "https://example.org" }` the final brace closes the group.

A lone apostrophe can introduce a Rust lifetime such as `'a`. General single-quoted strings have no quoting role in the outer grammar. Authors can enclose text that depends on another language’s quoting conventions in a verbatim block.

### Examples of declaration boundaries

This `.bloom` source should yield three top-level declarations. Read each `foo` independently for this parsing example.

```text
fn foo() {
  flowchart {
    // ... mermaid goes here ...
  }
}

class Bar:
  // this is contained in the above
  // as is this

  def method():
    flowchart {
      // .. mermaid goes here too ..
    }

fn foo() {
  unbalanced {
      ::: // begin verbatim text
      foo --} bar
      or [22,00) interval
      ::: // end verbatim text
  }
}
```

1. The first function contains one Mermaid flowchart. For this to work, the `flowchart` varietal carries the core `#code` tag accepted by the Rust function body.
2. `Bar` contains both comment lines and one method. The method contains the second flowchart. The blank line before `def` belongs to the class, while the blank line before the next `fn` separates declarations. The reference indentation is that of `class Bar:`. The method is deeper than the class header even though it lines up with the preceding comments.
3. The final function contains one `unbalanced` item. Inside its braces, the first bare `:::` line opens a verbatim region. Bloom passes `foo --} bar` and `or [22,00) interval` through to the varietal grammar. Brace matching resumes after the closing fence, with both the item and function braces still open.

## Quoted intent

In a grammar position that admits intent, matching runs of two or more single quotes delimit the expression. Both `'' this is an intent ''` and `Foo<''this is an intent too''>` use the two-apostrophe form. Paragraph grouping passes the source through to the varietal grammar.

## Writing declarations in Bloom files

> **`A-standalone-declarations`**: **A `.bloom` file can mix bare declarations and Bloom directives, with comments and documentation**
> Property: A `.bloom` file starts in Bloom paragraph mode. Bare declarations use the flora available to the file. A directive must select a flora or a varietal and uses the same grammar and closing line as its Markdown counterpart. An unqualified `:::{bloom}` opener in a `.bloom` file is an error. Line comments start with `//` and run to the end of the line. Doc comments start with `///` and must immediately precede the declaration they document.
> Authority: `R-project-sources`
> - Criterion `mixed-declarations` [test]: Read the example below and find `Foo`, `Bar`, and `Baz` exactly once. Exercise both selector forms in a standalone file and obtain the same declarations as in Markdown. Reject the unqualified opener in the standalone file. After the closing `:::`, read a bare declaration from another available flora.
> - Criterion `comments` [test]: Read the trailing comment on `Foo` and check that only `Bar` and `Baz` have documentation, each with its own doc text. Report an unattached doc comment at end of file or immediately before a directive’s closing line.
> - Criterion `rust-attribute` [test]: Read a bare `#[derive(Serialize)]` followed on the next line by `struct Bar { }`. Pass both lines to the Rust flora as one paragraph with the attribute intact.

```text
struct Foo { } // from Rust flora

/// Doc comment
struct Bar { }

:::{bloom} rust
/// ... Doc comment ...
struct Baz {}
:::
```

`Foo` and `Bar` rely on varietal inference. Inside the directive, only the Rust flora’s varietals are candidates for `Baz`. The `///` lines document the declarations immediately following them.

## Writing declarations in Markdown

> **`A-markdown-declarations`**: **Authors can embed a declaration in Markdown and choose how precisely to select its grammar**
> Property: A Bloom directive opens with `:::{bloom}` and closes with `:::`. Its optional selector follows the closing brace on the opening line. In Markdown, an unqualified opener enters Bloom paragraph mode. With either selector, the flora’s grammar reads the section body as a sequence and determines declaration boundaries. A `flora` selector admits that flora’s varietals. A `flora.varietal` selector restricts the sequence to the named varietal. Bloom directives cannot nest.
> Authority: `R-markdown-specification`
> - Criterion `selector-scope` [test]: Read the same uniquely recognizable WIT declaration under `:::{bloom}`, `:::{bloom} wasm`, and `:::{bloom} wasm.wit`. All three yield the same named declaration of the Wasm flora’s `wit` varietal. When two flora recognize the same input, selecting one flora restricts the candidates to its varietals. An explicit varietal selector uses only that grammar.
> - Criterion `sequence` [test]: Put `struct Foo { }` and `struct Bar { }` on adjacent lines. In Markdown with `:::{bloom}`, report extra input in the paragraph. With either `:::{bloom} rust` or `:::{bloom} rust.struct`, parse both declarations on adjacent lines. Insert a blank line and obtain both declarations in all three forms. Append a token that cannot start another declaration and report an error at that token.
> - Criterion `nested-directive` [test]: In each permitted section form in Markdown and `.bloom` files, report an error at a nested Bloom directive opener. Accept two successive sections when the first closes before the second opens.
> - Criterion `surrounding-prose` [test]: Change the rationale before a directive while keeping its body fixed. The resulting declaration and its criteria stay the same. Change a quoted intent inside the body and check that the varietal receives the revised intent.

| Opening line | How Bloom reads the body |
| --- | --- |
| `:::{bloom}` | Enter Bloom paragraphs from Markdown. Infer each paragraph’s varietal across the available flora. |
| `:::{bloom} flora` | Read a sequence with the named flora’s grammar, allowing any of its varietals. |
| `:::{bloom} flora.varietal` | Read a sequence using the named varietal’s grammar. |

The surrounding Markdown gives the design its color. Authors can explain why a choice matters, who depends on it, or which alternative they considered. Inside a declaration, quoted intent occupies a grammar position and contributes to what the verifier assesses. See [Bloom’s own component interface expressed in Markdown](wasm.md).
