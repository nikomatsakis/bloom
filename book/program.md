# What is a Bloom program?

Bloom supports **spec-driven development**: writing down what must be true of a system, then checking that the system satisfies those expectations.

A Bloom project brings together declarations and the artifacts they describe. Bloom declarations can appear just about anywhere in your project: `.bloom` files, markdown docs (e.g., in an mdbook), or in your source code.

Wherever it appears, a Bloom **declaration** specifies *something* that must be true: about code, a diagram, an interface, or even another part of the specification. Declarations can constrain one another, and they need not specify every detail. Many choices can live only in the implementation.

## Bloom declarations

Bloom declarations can take many shapes. A simple example is a **requirement**: a named declaration whose content is written in words.

```text
req config ''The program must store the user's configuration.''
```

Here, `req` introduces a requirement named `config`. Its body is an **intent**: prose enclosed in matching runs of two or more single quotes (e.g., `''do this''`). The body can contain Markdown.

Declarations can also be more prescriptive. On the extreme end, you can use syntax from your programming language to say "there should be a programming language item like this". But even there, you can also insert an *intent* to avoid specifying the grungy details:

```text
/// This Bloom declaration says that there must be a Rust
/// `struct` named configuration. It also says what kind of
/// data should be in there.
pub struct Configuration {
    /// Is telemetry enabled?  
    ///
    /// Default: true.
    telemetry: bool,

    /// Mapping from users to AWS account-ids.
    /// Here we use an intent to avoid being too prescriptive about how
    /// it is stored (BTreeMap? HashMap? Vector of pairs? whatever)
    account_ids: ''map from `Path` to a directory to AWS Account Id'',
    
    /// You can even just specify the vague kind of data
    /// and let the agent figure it out.
    ''list of pending tasks''
}
```

In between, you might use flowcharts or sequence diagrams to specify your requirement:

```text
fn load_configuration() -> Configuration {
  flowchart {
    // This is mermaid!
    home{"Configuration file in the user's home directory?"}
    home -->|Yes| user_config["Load and return the user's configuration"]
    home -->|No| system{"Configuration file in /etc?"}
    system -->|Yes| system_config["Load and return the system configuration"]
    system -->|No| defaults["Return Configuration::default()"]
  }
}
```

## How Bloom declarations are verified

Bloom provides a CLI tool called `bloom` that you can use to verify bloom declarations. When you run `bloom check` XXX

''here I think we would talk about the trust-but-verify concept, the idea of evidence files, and the workflow. We should talk about the recommended setup where you create an integration test that runs `bloom_test::check()` with `bloom-test` as a dev-dependency.  Then I think we can introduce the bloom CLI and how you can run it on your own (and also, when bloom is used as a dev-dependency, it should be a small shell that checks for and installs the `bloom` CLI if necessary)''

----


Bloom lets you express these expectations using familiar syntax mixed with descriptions in words. For example, this declaration requires a character’s name to be a `String`, while describing its inventory by purpose:

```text
struct Character {
    name: String,
    ''data to store the inventory'',
}
```

A Bloom program is a collection of these **declarations**. Each declaration has a **kind**[^declaration-kind] that determines its syntax and how it is verified. Here, the kind is `rust.struct`, supplied by the Rust **flora**. Other flora supply kinds for diagrams, interfaces, or other things an author wants to specify.

> **`A-declaration-kind`**: **Every declaration in a program has one kind**
> Property: A Bloom program consists of declarations. Each declaration has exactly one kind supplied by a flora. Several declarations may share a kind. Each declaration exposes an optional name determined by its kind.
> Authority: `R-flora-vocabulary`
> - Criterion `membership` [test]: Read a program with three distinct declarations, two of one kind and one of another. Enumerating the program yields exactly those declarations, each associated with its expected kind.
> - Criterion `optional-name` [test]: Ask `struct Character` for its name and obtain `Character`. Ask two anonymous flowcharts in the same function for their names and obtain no name for either. Enumerating the program still yields two distinct flowchart declarations.

## Bloom declarations





--- niko edit line here ---


  live in standalone `.bloom` files, in Markdown alongside the prose that explains them, or in `//` and `///` comments in Rust `.rs` files. [Bloom configuration and build](configuration-and-build.md) describes how these sources contribute to the same program.


> **`A-declaration-paragraph`**: **Each declaration paragraph has a fixed extent and exactly one complete reading**
> Property: For bare declarations in a `.bloom` file and inside an unqualified `:::{bloom}` section in Markdown or Rust comments, Bloom groups declaration lines by the [outer grammar](#finding-declaration-paragraphs). End of input or the section’s closing `:::` ends the final paragraph. Each declaration paragraph must parse in full as one declaration of one applicable kind.
> Authority: `R-project-sources`; `R-markdown-specification`
> - Criterion `extent` [test]: Place two one-line structs on adjacent lines and report extra input after the first declaration. Separate them with a blank line and obtain two declarations. Insert a blank line inside a nested delimiter group and keep the enclosing declaration together.
> - Criterion `indented-continuation` [test]: In the example below, keep `def method()` in the paragraph beginning with `class Bar:` across the blank line. Start a new paragraph at the following `fn foo()`. Indent the whole example uniformly and check that the same paragraph boundaries result.
> - Criterion `balance` [test]: Reject a mismatched closer such as `([)]`, a stray closer, and an unfinished group. Ignore delimiters inside the literal forms listed below and inside line comments. Preserve the original source for the kind grammar.
> - Criterion `comment-extent` [test]: Open a group with `{ // } "` and close it on the next line. For each literal form that can contain `//`, place `//` inside the literal and the group's closing `}` after the literal on the same line. In every case, match the opening brace to the closing brace outside the comment or literal.
> - Criterion `literal-extent` [test]: Put a blank line and a stray brace in each multiline literal form. A shorter quote run or an insufficient raw-string hash terminator keeps the literal open. Report an unterminated literal at end of input. Recognize a character literal beside a lifetime without consuming the latter as a string.
> - Criterion `unique-reading` [test]: Accept a paragraph recognized in full by exactly one candidate. Report an error when none recognizes it and ambiguity when two flora recognize it. Narrow the same ambiguous paragraph to one of those flora and check its resulting kind.
> - Criterion `unqualified-section` [test]: Repeat the adjacent-line and blank-line cases inside an unqualified section. In a second section, separate a Rust declaration and a Mermaid declaration by a blank line and infer the kind of each independently.

## Finding declaration paragraphs

Bloom’s outer grammar groups `()`, `[]`, and `{}` in matching, properly nested pairs. Blank lines inside a group or a multiline literal belong to that group or literal. Elsewhere, after one or more blank lines, compare the next nonblank line with the first line of the current paragraph. A more deeply indented line continues that paragraph. A line at the same or lesser indentation starts a new one. A Bloom directive and its closing `:::` also form a group. Blank lines in its body are handled within the directive. A `:::` line inside a multiline literal remains part of the literal. The original text, including indentation, is passed to the kind parser.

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

1. The first function contains one Mermaid flowchart. For this to work, the `flowchart` kind carries the core `#code` tag accepted by the Rust function body.
2. `Bar` contains both comment lines and one method. The method contains the second flowchart. The blank line before `def` belongs to the class, while the blank line before the next `fn` separates declarations. The reference indentation is that of `class Bar:`. The method is deeper than the class header even though it lines up with the preceding comments.
3. The final function contains one `unbalanced` item. Inside its braces, the first bare `:::` line opens a verbatim region. Bloom passes `foo --} bar` and `or [22,00) interval` through to the kind grammar. Brace matching resumes after the closing fence, with both the item and function braces still open.

## Quoted intent

In a grammar position that admits intent, matching runs of two or more single quotes delimit the expression. Both `'' this is an intent ''` and `Foo<''this is an intent too''>` use the two-apostrophe form. Paragraph grouping passes the source through to the kind grammar.

## Writing declarations in Bloom files

> **`A-standalone-declarations`**: **A `.bloom` file can mix bare declarations and Bloom directives, with comments and documentation**
> Property: A `.bloom` file starts in Bloom paragraph mode. Bare declarations use the flora available to the file. A directive must select a flora or a kind and uses the same grammar and closing line as its Markdown counterpart. An unqualified `:::{bloom}` opener in a `.bloom` file is an error. Line comments start with `//` and run to the end of the line. Doc comments start with `///` and must immediately precede the declaration they document.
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

`Foo` and `Bar` rely on kind inference. Inside the directive, only the Rust flora’s kinds are candidates for `Baz`. The `///` lines document the declarations immediately following them.

## Writing declarations in Markdown

> **`A-markdown-declarations`**: **Authors can embed a declaration in Markdown and choose how precisely to select its grammar**
> Property: A Bloom directive opens with `:::{bloom}` and closes with `:::`. Its optional selector follows the closing brace on the opening line. In Markdown, an unqualified opener enters Bloom paragraph mode. With either selector, the flora’s grammar reads the section body as a sequence and determines declaration boundaries. A `flora` selector admits that flora’s kinds. A `flora.kind` selector restricts the sequence to the named kind. Bloom directives cannot nest.
> Authority: `R-markdown-specification`
> - Criterion `selector-scope` [test]: Read the same uniquely recognizable WIT declaration under `:::{bloom}`, `:::{bloom} wasm`, and `:::{bloom} wasm.wit`. All three yield the same named declaration of the Wasm flora’s `wit` kind. When two flora recognize the same input, selecting one flora restricts the candidates to its kinds. An explicit kind selector uses only that grammar.
> - Criterion `sequence` [test]: Put `struct Foo { }` and `struct Bar { }` on adjacent lines. In Markdown with `:::{bloom}`, report extra input in the paragraph. With either `:::{bloom} rust` or `:::{bloom} rust.struct`, parse both declarations on adjacent lines. Insert a blank line and obtain both declarations in all three forms. Append a token that cannot start another declaration and report an error at that token.
> - Criterion `nested-directive` [test]: In each permitted section form in Markdown and `.bloom` files, report an error at a nested Bloom directive opener. Accept two successive sections when the first closes before the second opens.
> - Criterion `surrounding-prose` [test]: Change the rationale before a directive while keeping its body fixed. The resulting declaration and its criteria stay the same. Change a quoted intent inside the body and check that the kind receives the revised intent.

| Opening line | How Bloom reads the body |
| --- | --- |
| `:::{bloom}` | Enter Bloom paragraphs from Markdown. Infer each paragraph’s kind across the available flora. |
| `:::{bloom} flora` | Read a sequence with the named flora’s grammar, allowing any of its kinds. |
| `:::{bloom} flora.kind` | Read a sequence using the named kind’s grammar. |

The surrounding Markdown gives the design its color. Authors can explain why a choice matters, who depends on it, or which alternative they considered. Inside a declaration, quoted intent occupies a grammar position and contributes to what the verifier assesses. See [Bloom’s own component interface expressed in Markdown](wasm.md).


## Writing declarations in Rust comments

Bloom sections can live beside implementation code, including in Rust doc comments. The comment prefix wraps the same directive syntax used in Markdown.

> **`A-rust-comment-declarations`**: **Rust line comments can contain Bloom sections**
> Property: In a `.rs` file, Bloom reads sections from consecutive comment-only lines introduced by `//` or `///`. After removing each line’s leading indentation, comment prefix, and at most one following space, it interprets Bloom openers, selectors, bodies, and closing lines as in Markdown. It preserves the remaining indentation and maps declaration locations back to the Rust source. Only actual Rust line comments are eligible. A section must close within its consecutive run of comment lines.
> Authority: `R-project-sources`
> - Criterion `comment-forms` [test]: Embed the same declaration using `//` and `///`, with each of the unqualified, flora, and kind selectors. Obtain the same declaration as from the corresponding Markdown section. Also accept a section whose lines mix the two supported prefixes.
> - Criterion `body-preservation` [test]: Indent a comment block inside a Rust module and include nested declaration indentation, a comment-only blank line, and a Bloom `//` comment after the Rust comment prefix. Check that prefix removal preserves the declaration body and paragraph boundaries. Repeat with LF and CRLF line endings.
> - Criterion `lexical-scope` [test]: Put apparent comment sections inside ordinary strings, multiline raw strings, and block comments. Discover none of them. Ignore ordinary Rust code and comment prose outside Bloom sections; discover two successive complete sections exactly once each.
> - Criterion `section-boundary` [test]: Interrupt an open section with Rust code, a physically blank line without a comment prefix, or end of file. Report an unclosed section rather than joining separate comment runs. Reject a nested Bloom opener using the same rule as Markdown.
> - Criterion `source-location` [test]: Introduce an invalid declaration token in an indented doc-comment section and check that its diagnostic identifies the token’s line and column in the original `.rs` file.

For example, a Rust source file can contain:

```rust,ignore
/// A character's inventory representation can evolve.
///
/// :::{bloom} rust.struct
/// struct Character {
///     name: String,
///     ''data to store the inventory'',
/// }
/// :::
```

Replacing the outer `///` prefixes with `//` gives an ordinary-comment section with the same declaration. A blank line inside a section still needs its comment prefix. Comment prose outside sections is not a Bloom declaration.

This source form supports comment-only `//` and `///` lines; trailing comments after Rust code, `//!`, block comments, and `#[doc = ...]` attributes are not declaration sources. It does not restrict declarations to Rust kinds: the enclosing `Bloom.toml` selects the available flora as usual. Placement in a doc comment does not by itself establish correspondence with the documented Rust item; the declaration’s kind still determines how its subject is identified.

[^declaration-kind]: Here, “kind” means a kind of declaration; it does not refer to Haskell’s kinds or higher-kinded types (HKT).
