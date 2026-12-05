# Finding declaration boundaries

Markdown lets an author explain why a specification matters beside the declarations that express it. A `.bloom` file lets the author start directly with declarations. These two starting points explain the three directive forms. In Markdown, `:::{bloom}` enters the paragraph list a standalone file already starts in. Each paragraph must have exactly one complete reading. Either source can use `:::{bloom} rust` to hand a whole section to the Rust grammar, or `:::{bloom} rust.struct` to restrict it to structs. Two adjacent structs illustrate the difference. They need a blank line in paragraph mode. Either Rust selector can read them on adjacent lines. Directives cannot nest.

Two questions drove paragraph parsing. How much text belongs to this declaration? Which varietal can read that text? A single combined grammar was attractive for cross-flora extension points. What the author needs when two varietals accept the same paragraph, though, is an ambiguity they can resolve with a selector. Fixing the paragraph extent first lets us specify that outcome independently of how the flora parsers implement it.

The [boundary examples](../program.md#examples-of-declaration-boundaries) preserve three cases to try together:

1. A Rust function contains a Mermaid flowchart. Its braces enclose the whole declaration even if the function contains blank lines. A `#[derive(Foo)]` line must likewise stay with the struct on the next line. This example also ruled out `#` as a Bloom line-comment marker.
2. A class contains a method with another flowchart. A blank line after the class’s comments should keep the method in the class because `def method():` is indented relative to `class Bar:`. A rule that ends every balanced paragraph at a blank line would lose the method.
3. An embedded language can contain `foo --} bar` and `[22,00)`. The author can fence those lines with bare `:::` inside a braced group. The embedded grammar gets the text and the outer parser can still find the actual closing brace.

Trying to make the outer scanner understand every language’s strings led to trouble with `'a` lifetimes, character literals such as `'{'`, and languages with single-quoted strings. Bloom settled on a shared [table of opaque forms](../program.md#finding-declaration-paragraphs), including intent delimited by two or more apostrophes. `//` shields braces and quotes through end of line. Inside a literal the same characters belong to the literal.

The first item-list design owned the braces. The class example suggested a better division of work. The enclosing grammar supplies `{` and `}`, `[` and `]`, or just `:`. `paragraphs[P]` reads the interior. A comment after the opener is fine. The first content line after the newline establishes the baseline, and the enclosing grammar gets its closer or the next dedented line back. The [item-list design](../flora.md#item-lists) gives the detailed rules. These spellings emerged from working through the examples. The examples are a way to evaluate later simplifications.

## Resulting records

- Requirements — [R-project-sources](../requirements.md#R-project-sources), [R-markdown-specification](../requirements.md#R-markdown-specification), [R-cross-flora-contexts](../requirements.md#R-cross-flora-contexts).
- Decisions — [D-flora-grammar-format](../requirements.md#D-flora-grammar-format).
- Anchors — [A-declaration-paragraph](../program.md#A-declaration-paragraph), [A-standalone-declarations](../program.md#A-standalone-declarations), [A-markdown-declarations](../program.md#A-markdown-declarations), [A-itemlist-context](../flora.md#A-itemlist-context), [A-flora-grammar-dialect](../flora.md#A-flora-grammar-dialect).
