# Grammar

This chapter defines the grammar of Bloom as the language develops. The grammar
below is a provisional starting point for the declarations used in the
[Bloom model of Bloom](../bloom/bloom.bloom), not a complete language specification
or a description of what the current parser accepts.

The corresponding [syntax data model](../bloom/core/syntax.bloom) describes the
authored tree in Bloom. It covers module headers, declarations, members,
conditions, types, expressions, patterns, and intent/attribution wrappers. Nodes
retain documentation and source correspondence; recovery can preserve incomplete
or ambiguous input. Resolved model entities refer to this syntax rather than an
unspecified syntax-tree field. Neither these definitions nor the grammar settle
the parsing and semantic questions listed at the end of this chapter.

## Notation

The productions use EBNF: quoted text denotes literal syntax, juxtaposition
denotes a sequence, `|` denotes a choice, `[ ... ]` an optional part, and
`{ ... }` zero or more repetitions. A quoted `","` is a literal comma in Bloom;
sequences do not need commas between their elements. The semicolons ending
productions below belong to the grammar notation, not to the syntax they describe.
Lexical rules for identifiers and string escapes remain to be specified.

## Newlines and expression boundaries

A newline terminates a complete expression. An expression continues onto the
next line only when it is incomplete at that newline. This is a syntactic rule:
neither indentation, name resolution, nor tokens on the next line can change
whether the preceding expression ended.

```text
foo
(bar)
```

These are two expressions, not a call. A call's opening `(` must occur before
the newline after its callee. The same rule applies to indexing, member access,
and other postfix operations: the next line cannot extend an already complete
expression.

```text
let total = first +
    second

let result = foo(
    bar
)

let field = value.
    member
```

Each of these continues because a required operand, closing delimiter, or member
is still missing. Open grouping, argument, and collection delimiters keep the
enclosing expression incomplete; line breaks inside them are whitespace and do
not replace required commas. A block body instead contains its own statements,
whose expressions follow the newline rule even while the block's `}` is pending.
Newlines within string or intent literals are part of the literal.

Optional syntax does not make an otherwise complete expression incomplete.
For example, `return` followed by a newline is a return without a value; a value
on the next line is a separate expression. An optional `else` must begin on the
same line as the preceding branch's closing `}`.

An explicit `;` can separate statements on the same line. A complete statement
can also end immediately before its enclosing `}` or the end of the file.
A semicolon does not repair an incomplete expression. These boundaries apply
to condition expressions and the right-hand sides of bindings and assignments
as well as standalone expression statements. The examples later in this chapter
may still use explicit semicolons.

## Models and file-based modules

A model is one top-level view of a system and a package and naming boundary,
loosely corresponding to a Rust crate. It resides in a directory containing
`Model.toml` with model metadata, alongside its `.bloom` files. The metadata
schema remains to be designed. Its modules are defined by
files, not by declarations inside the language. Relative to the model source
root, `foo.bloom` contains module `foo`, and `foo/bar.bloom` contains its submodule
`foo.bar`. Each file contains the items belonging to that module. There are no
named `mod` declarations, inline modules, or declarations required to include
submodules. An optional `mod<...>(...)` header configures the current file's module.

A dotted cross-reference such as `compiler.foo.bar.Symbol.name` identifies a
field through its model, module hierarchy, and enclosing declarations. Paths
inside Bloom currently use `::`; the relationship between the two spellings
remains to be finalized.

A `Bloom.toml` defines the workspace and lists models with their sources, alongside
Rust crates or Cargo workspaces. Entries can be explicit or populated by scanning
from `.` for directories containing `Model.toml` or `Cargo.toml`, respectively.
The TOML schemas, model naming, source-root details, traversal rules, and whether
a submodule requires a parent module file remain open.

The module header can declare generic and value parameters:

```text
mod<T>(context: 'context available throughout this module');

fn inspect(value: T) {
    'Inspect value using context.'
}
```

The filename supplies the module name. Value parameters describe context reachable
from all code in the module; internal calls implicitly provide those values.
The semicolon and optional header `where` clause below are provisional. How
external callers supply context, how module instances are identified, and whether
submodules inherit context remain open. This does not prescribe global storage.

## Declaration skeleton

```ebnf
module_file = [ module_header ] { item } ;
module_header = { doc_comment } "mod" [ generic_parameters ]
                "(" [ parameters ] ")" [ where_clause ] ";" ;
item        = { doc_comment } (declaration | condition | intent) ;
declaration = [ "ghost" ] declaration_core ;
declaration_core = import | data | structure | enumeration
                 | function | trait | implementation | diagram ;

diagram     = "diagram" name "mermaid" block_text_literal ;

import      = "use" path [ "as" name ] ";" ;
data        = "data" name [ generic_parameters ] [ where_clause ] data_body ;
structure   = "struct" name [ generic_parameters ] [ where_clause ] data_body ;
enumeration = "enum" name [ generic_parameters ] [ where_clause ] enum_body ;
trait       = "trait" name [ generic_parameters ] [ where_clause ] body ;
implementation = "impl" [ generic_parameters ] type [ "for" type ] [ where_clause ] body ;
condition   = ("assert" | "requires" | "ensures") [ name ":" ] expression [ ";" ] ;

function    = [ "async" ] "fn" name [ generic_parameters ] "(" [ parameters ] ")"
              [ "->" type ] [ where_clause ] (function_body | ";") ;
parameters  = parameter { "," parameter } [ "," ] ;
parameter   = name ":" type | intent ;

body        = "{" { item } "}" ;
function_body = block ;
expression  = or_intent<structured_expression> ;
data_body   = "{" { { doc_comment } (field | declaration | condition | intent) } "}" ;
field       = [ "ghost" ] name ":" type ";" ;
enum_body   = "{" { { doc_comment } (variant | condition | intent) } "}" ;
variant     = name [ data_body ] "," ;

generic_parameters = "<" generic_parameter { "," generic_parameter } [ "," ] ">" ;
generic_parameter  = [ parameter_kind ] name [ ":" bounds ] ;
parameter_kind     = "type" | intent ;
generic_arguments  = "<" type { "," type } [ "," ] ">" ;
bounds             = bound { "+" bound } ;
bound              = path ;
where_clause       = "where" where_predicate { "," where_predicate } [ "," ] ;
where_predicate    = type ":" bounds | intent ;

type        = or_intent<structured_type> ;
structured_type = [ permission ] type_atom [ ".." type_atom ] ;
type_atom   = or_intent<structured_type_atom> ;
structured_type_atom = path | list_type | map_type | set_type | tuple_type
                     | "(" type ")"
                     | "(" type ":" predicate ")" ;
list_type   = "[" type "]" ;
map_type    = "[" type "->" type "]" ;
set_type    = "{" type "}" ;
tuple_type  = "(" ")" | "(" type "," [ type { "," type } [ "," ] ] ")" ;
predicate   = expression ;
permission  = "given" | "shared" | "mut" | "shared" "mut"
            | "[" path { "," path } "]" ;
path        = path_segment | path "::" path_segment ;
path_segment = name [ generic_arguments ] ;
name        = or_intent<identifier> ;
```

These productions sketch declaration structure. Function bodies have a separate
Rust-like pseudocode grammar, defined below, with its own access operators.
This is a selected vocabulary rather than the full Rust grammar. Nested `data` declarations express an is-a
relationship, independently of their implementation representation.

Every type position accepts intent, including field types, parameter and return
types, and generic arguments. Permissions can also qualify an intent-described
type through the `name` production.

```text
fn lookup(key: 'a symbol identifier') -> shared 'the matching symbol' {
    'Find the symbol corresponding to key.'
}

struct Cache {
    entries: ['a stable key' -> 'a cached result'];
}
```

## Prelude and composite types

The prelude provides `Option<T>` with `Some` and `None`, and `Result<T, E>` with
`Ok` and `Err`. `Some` carries a `value: T`; `Ok` carries a `value: T` and `Err`
carries an `error: E`. These are conceptual data shapes without a prescribed
storage layout. Constructor syntax, unqualified variant names, methods, and
error-propagation syntax remain to be designed.

The Bloom prelude provides `String`, `Path`, `Uint`, `Int`, and `Real` without
requiring explicit imports. It also provides the Rust scalar names:

- `u8`, `u16`, `u32`, `u64`, `u128`, and `usize`.
- `i8`, `i16`, `i32`, `i64`, `i128`, and `isize`.
- `f32`, `f64`, `bool`, and `char`.

Their initial definitions are in [prelude.bloom](../bloom/prelude.bloom).
The abstract `Uint`, `Int`, and `Real` leave machine width or precision open;
the Rust numeric names express the corresponding ranges or floating-point formats.
See the Rust Reference for [numeric types](https://doc.rust-lang.org/reference/types/numeric.html),
[booleans](https://doc.rust-lang.org/reference/types/boolean.html), and
[characters](https://doc.rust-lang.org/reference/types/char.html).
Bloom conversion, overflow, and numeric inference rules remain to be designed.

Including `char` as a type does not introduce character-literal syntax: single
quotes still denote intent. Character value construction remains open.

Use a named type when the relevant data has been defined. Intent is particularly
useful when that data has not yet been modeled or the author chooses to leave it
open. Every type position still permits intent.

- `[T]` describes a collection of values of type `T`, without selecting storage.
- `[K -> V]` describes a map from keys of type `K` to values of type `V`.
- `{T}` describes a set of values of type `T`.
- `(A, B)` describes a tuple, with additional elements permitted. `()` is the empty
  tuple and `(T,)` is a one-element tuple; `(T)` only groups a type. A trailing
  comma is also allowed for larger tuples.
- `A .. B` describes a range represented conceptually by a pair of endpoints of
  types `A` and `B`. `Uint .. Uint`, for example, can describe a line range.
- `(T : Predicate)` describes values of `T` satisfying a predicate. Predicates use
  expression syntax, including intent and structure–intent pairs.

```text
data FileLines {
    file_path: Path;
    lines: Uint .. Uint;
    contents: 'hash of the referenced lines';
}

data Example {
    references: [FileLines];
    by_path: [Path -> [FileLines]];
    visited: {Path};
    position: (Path, Uint, Uint);
    described: (String, 'a value whose type is left open');
    level: (Uint : 0..4);
}
```

Tuple elements, map keys and values, and set elements are all type positions and
can contain intent or other composite types. These forms describe logical data;
they do not select a storage representation. The `->` in a map type separates
key and value types; the give-away expression operator remains `→`.

In a type position, `Uint .. Uint` describes the endpoint pair. In the predicate
`0..4`, the range constrains the allowed value. The syntax intentionally shares
the expression vocabulary; endpoint inclusion and the general rule for interpreting
an expression as a predicate still need to be defined. How a predicate refers to
the value being constrained is also open.

Predicated types generate verification obligations. Type checking may establish
some mechanically; the existence of the type annotation does not itself prove
the predicate. The identities and attachment points for these claims remain to
be designed. Collection ordering, key and element equality for maps and sets,
range validation rules, and permission binding in compound types remain open.

## Intent, strings, and documentation

Single-quoted text expresses natural language intent; triple-single-quoted text
expresses block intent. Double-quoted text is reserved for literal string values
in the modeled program. Bloom has no separate character-literal form.

```ebnf
intent         = "'" quoted_text "'"
               | "'''" block_text "'''" ;
quoted_text    = ? text up to the matching unescaped single quote ? ;
block_text     = ? text up to the matching unescaped triple single quote ? ;
```

Triple single quotes are recognized as an opening delimiter before a single
quote. Block intent can span lines and contain individual apostrophes. Escape
rules and the lexical grammar for literal string values remain to be specified.

Doc-comments begin with `///` and describe the following declaration or member.
Intent need not eventually be converted into formal syntax.

## Retaining intent alongside structure

The parameterized grammar pattern `or_intent<G>` accepts intent, a structured
form, or a structured form paired with its retained intent:

```ebnf
or_intent<G> = intent | G | "(" G "~" intent ")"
             | "(" or_intent<G> "~" attribution ")" ;
attribution = "@" identifier ;
```

Here `G` is a grammar parameter, not a Bloom type parameter. The skeleton applies
this pattern to names, types, and expressions; its application to other positions
will develop with the grammar. Some productions consequently admit overlapping
parses; disambiguation rules remain open.

```text
requires (graph.nodes().len() > 1 ~ 'graph is not empty')
```

This pair intentionally illustrates a possible conflict: `> 1` requires at least
two nodes, while “not empty” ordinarily requires at least one. The pairing retains
both claims for comparison; it does not establish their equivalence. Tools should
surface a discrepancy for human resolution rather than silently choose a side.
A provisional attribution form uses the same wrapper:

```text
assert Nonempty: ((graph.nodes().len() > 0 ~ 'graph is not empty') ~ @alice)
```

Attribution identifies an actor, human or agent. Distinct agents need distinct
identities; `@agent` must not erase which agent participated. The meaning of bare
attribution and syntax for proposal, confirmation, and checking remain open.
Attribution alone does not establish acceptance or correctness.

## Pseudocode bodies and logical data

Function bodies mix Rust-like pseudocode, intent, declarations, and conditions.
The following productions cover the initial expression and statement vocabulary.
They describe syntax categories rather than a precedence-resolved parser grammar.

```ebnf
block          = "{" { statement } [ expression ] "}" ;
statement      = { doc_comment } (declaration | condition | let_statement
               | assignment | expression statement_end | control_expression | intent) ;
let_statement  = [ "ghost" ] "let" pattern [ ":" type ] "=" expression statement_end ;
assignment     = expression assignment_op expression statement_end ;
statement_end  = ";" | line_end | ? immediately before the enclosing "}" or end of file ? ;
line_end       = ? a newline terminating a complete expression under the rules above ? ;
assignment_op  = "=" | "+=" | "-=" | "*=" | "/=" | "%="
               | "&=" | "|=" | "^=" | "<<=" | ">>=" ;

structured_expression = path | literal | "(" expression ")" | block
               | unary_expression | binary_expression | postfix_expression
               | control_expression | async_expression | jump_expression
               | tuple_expression | list_expression | map_expression | set_expression ;
tuple_expression = "(" ")"
                 | "(" expression "," [ arguments ] ")" ;
list_expression = "[" [ arguments ] "]" ;
map_expression = "[" map_entry { "," map_entry } [ "," ] "]" ;
map_entry      = expression "->" expression ;
set_expression = "{" [ arguments ] "}" ;
unary_expression = unary_op expression ;
unary_op       = "!" | "-" | "+" | "*" ;
binary_expression = expression binary_op expression ;
binary_op      = "+" | "-" | "*" | "/" | "%" | "==" | "!="
               | "<" | "<=" | ">" | ">=" | "&&" | "||"
               | "&" | "|" | "^" | "<<" | ">>" | ".." | "..=" ;
postfix_expression = expression "(" [ arguments ] ")"
               | expression "." path_segment
               | expression "[" expression "]"
               | expression "." "await"
               | expression "!"
               | expression "→" path_segment ;
arguments      = expression { "," expression } [ "," ] ;

control_expression = if_expression | match_expression | for_expression
                   | while_expression | loop_expression ;
if_expression  = "if" expression block [ "else" (block | if_expression) ] ;
match_expression = "match" expression "{" { match_arm } "}" ;
match_arm      = pattern [ "if" expression ] "=>" expression "," ;
for_expression = "for" pattern "in" expression block ;
while_expression = "while" expression block ;
loop_expression = "loop" block ;
async_expression = "async" block ;
jump_expression = "return" [ expression ] | "break" [ expression ] | "continue" ;

pattern        = or_intent<structured_pattern> ;
structured_pattern = "_" | path | literal
                   | "(" pattern { "," pattern } [ "," ] ")"
                   | path "(" pattern { "," pattern } [ "," ] ")" ;
literal        = number | string_literal | "true" | "false" ;
number         = ? numeric literal; lexical details to be defined ? ;
string_literal = ? double-quoted literal string; escapes to be defined ? ;
```

Calls and member selection compose: `f(x)` is a function call and
`x.method(y)` is a method call. Member names and arguments may contain intent.
Functions can be declared `async fn`; `async { ... }` constructs an async block,
and `task.await` awaits a result. Async type and execution rules remain open.
The optional final expression sketches a possible block result; the rule for
selecting a block's result remains open now that expression statements can end
at newlines. Control-flow expressions can stand alone without a semicolon.
Patterns are an initial subset, extensible with intent.

Prefix `!x` is logical negation; postfix `x!` requests a mutable reference.
The ordinary unary and binary vocabulary is included, but operator typing,
precedence, and associativity still need explicit rules. In particular, generic
arguments versus comparisons, shifts versus closing angle brackets, and postfix
operators versus condition boundaries require disambiguation.

### Composite expressions

Tuple, list, map, and set expressions mirror their type syntax:

```text
let position: (Path, Uint, Uint) = (file_path, 12, 3);
let names: [String] = ["alpha", "beta"];
let counts: [String -> Uint] = ["alpha" -> 1, "beta" -> 2];
let visited: {Path} = {first_path, second_path};
let lines: Uint .. Uint = 12..20;
let nested = ["selected" -> ['the first selected item', second_item]];
```

Every element, key, value, and range endpoint is an expression and can therefore
be intent or a structure–intent pair. Composite expressions can nest. `()` and
`(value,)` construct empty and one-element tuples; `(value)` groups an expression.
`[]` constructs an empty list. Comma-separated forms permit a trailing comma.
The ASCII `->` separates a map key from its value; transfer still uses `→`.

The empty-map spelling remains open. Set syntax overlaps block syntax for empty
and single-element braces, so the parser needs a disambiguation rule; the draft
does not yet choose one. Duplicate map keys, set equality, and range endpoint
semantics also require definition.

### Access and transfer

- Referencing `x` gives a shared reference, shorthand for `x.share`.
- `x!` gives a mutable reference.
- `→` gives away its receiver: `x→share` gives `x` away, unlike `x.share`.

The draft admits the arrow before a member name so it composes with calls, such
as `x→method()`. The precise typing of these forms, including the result of
`x→share`, is still to be worked through. The spelling `share` here does not yet
settle the relationship between shared references and the `shared` ownership
permission. In signatures, `->` continues to introduce a return type.

```text
async fn process(items: 'a collection of work items') {
    for item in items {
        if 'item needs processing' {
            let result = process_one(item).await;
            record(result);
        } else {
            assert 'skipping this item is acceptable'
        }
    }
}
```

### Type checking

Bloom should support a type checker for the structured portions of a model.
A full borrow checker is not required; lightweight checking of access and
ownership may still be useful. The type system, the treatment of unresolved
intent, and the exact scope of those checks remain to be designed. A successful
type check should not be presented as full borrow-safety verification.

The `ghost` modifier marks logical entities that are discussed in the model but
are not materialized in the implementation. The draft permits it on fields and
declarations. Which declaration kinds it meaningfully qualifies, and rules for
using ghost entities from other logic, remain open.

```text
data Graph {
    ghost reachable: 'the logical set of reachable nodes';
}

fn visit(graph: Graph) {
    requires 'graph has an entry node'
    ensures 'every reachable node has been visited'

    'Visit the reachable nodes in a suitable order.'
    assert 'no reachable node was missed'
}
```

## Paths and aliases

Every path segment is a `name` with optional type arguments, so intent can
describe either a whole path or an individual segment. Arguments can occur on
any segment, as in `collections<Key>::Map<Value>`, and can themselves be intent.
Imports may give the selected path a local name:

```text
use symbols::'the local function symbol' as LocalFn;
```

A path such as `foo::'path-to-baz'::baz` uses intent for its middle segment.
Member selection uses `.`, so `foo.'path-to-baz'.baz` is also expressible.

## Generic declarations

Functions, data, structs, enums, and traits may declare generic parameters after
their name. Implementations may declare them immediately after `impl`.
Each parameter has an optional kind followed by a name and optional bounds.
An omitted kind defaults to `type`: `<T>` and `<type T>` declare the same kind
of parameter. An explicit kind is either the keyword `type` or an intent string,
such as `'callee'`; `intent` is a grammar production, not a literal kind keyword.

Bounds follow `:` and can be combined with `+`. A `where` clause follows the
function signature (including its return type), or the header of a data, struct,
enum, trait, or implementation declaration, before its body. Its comma-separated
predicates can express bounds or natural language intent.

```text
struct Box<T> {
    value: T;
}

fn identity<type T>(value: given T) -> given T {
    'Return value unchanged.'
}

fn describe<T: Display + 'has a stable identity'>(value: T)
    where T: 'can be described without external state'
{
    'Describe value.'
}

fn foo<'callee' T>() {
    'Behavior involving the callee T; the rules for this parameter kind remain open.'
}
```

Generic modules use the file-level `mod<...>(...)` header, without a module name
or inline body. The type grammar admits applications such as `Box<T>`. The intent kind in
`foo<'callee' T>` records a proposed meaning, not a fully defined callee-parameter
facility. The detailed meaning of bounds, generic defaults, and arguments for
kinds other than types remain open.

## Named diagrams

Diagrams are named entities referenced by conditions, code, and other views.
The initial format is Mermaid, including flowcharts and sequence diagrams. The
body uses the block delimiter but is interpreted as Mermaid source in this
context, rather than natural language intent.

```ebnf
block_text_literal = "'''" block_text "'''" ;
```

```text
diagram ValidationFlow mermaid '''
flowchart LR
    Parse --> Resolve
    Resolve --> Check
'''

assert FollowsFlow: 'validation follows ValidationFlow'
```

Valid Mermaid syntax does not establish implementation conformance. Links to
individual nodes, participants, and steps, and their correspondence to other
entities, still need syntax and semantics.

## Conditions and contracts

`assert` states a claim at a point or scope, `requires` states a precondition,
and `ensures` states a postcondition. Each accepts an expression, intent, or a
structure–intent pair through `or_intent<structured_expression>`. The draft allows
these conditions at the top level and within declarations. Their expressions
follow the newline rules above, and semicolons are optional. Precise scope rules
and pre-state and result references remain to be defined.

A condition is the common concept behind `assert`, `requires`, and `ensures`.
An assertion is simply an `assert` condition, not a distinct declaration or
wrapper. All three forms can carry an optional `name:` for cross-references and
evidence.

Conditions should be usable just about anywhere in a model, including at the top
level, in modules, among data fields or enum variants, in traits and impls, and
within function pseudocode. They are not restricted to function contracts. The
grammar already admits all three forms in these bodies; how preconditions and
postconditions relate to each enclosing context remains to be developed.

```text
assert SelectivePrecision: 'A mature Bloom model can deliberately leave details unspecified.'

data Condition {
    name: 'an optional name by which this condition can be referenced';

    assert Placement: 'Conditions can appear at the top level or within just about any declaration.'
}

fn visit(graph: Graph) {
    requires HasEntry: 'graph has an entry node'
    ensures Complete: 'every reachable node has been visited'

    'Visit reachable nodes.'
    assert NothingMissed: 'no reachable node was missed'
}
```

Stating a condition does not mean it has been verified. Expression typing,
exact placement rules, condition name resolution, attribution, and links to
evidence remain to be designed.

## Grammar still to define

User-defined declaration kinds, including an EBNF representation linked to data
declarations, are deferred in the [idea backlog](./backlog.md#extensible-declaration-kinds).
EBNF support is intended to be an extension, not a core Bloom declaration.
The EBNF used to write this chapter does not introduce an `ebnf` language keyword.

- Expression precedence, associativity, remaining lexical rules, and block-result
  selection. Newline continuation follows the completeness rule above.
- Empty-map syntax, set-versus-block disambiguation, and duplicate map-key semantics.
- Type rules, access/transfer semantics, lightweight ownership checks, and contract scope.
- Prelude semantics, collection ordering, range endpoints, and predicate interpretation
  and generated claim identities.
- Ghost usage rules and condition name resolution.
- Disambiguation and wider application of `or_intent<G>`.
- Model configuration, module discovery, module instantiation, and context propagation.
- Bound semantics, generic defaults, non-type arguments, richer type expressions,
  receivers, and import groups.
- Full struct and enum syntax, including tuple forms and separator conventions.
- Facets, profiles, concept anchors, and cross-references.
- Attribution identity and roles, confirmation syntax, and diagram-element links.
- Lexical details and the general rules for embedding natural language.
