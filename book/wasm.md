# Specifying WIT interfaces

The Wasm flora supplies the `wit` varietal. A declaration takes the form `wit name { … }`. The body describes WIT content and can use quoted intent where the author wants to leave a detail open.

> **`A-wit-declaration`**: **A named WIT declaration can be checked against its annotated WIT file**
> Property: A `.wit` file identifies its Bloom declaration through an annotation. Verification checks the file’s WIT structure against the concrete parts of the declaration and assesses each intent in its grammar position.
> Authority: `R-flora-vocabulary`; `R-verification-graph`
> - Criterion `correspondence` [test]: Given two WIT files with the same package name, select the one annotated for the named Bloom declaration. Report missing correspondence when neither file identifies that declaration.
> - Criterion `content` [test]: Given a file with the matching annotation, detect a missing required resource. For an intent in a resource’s member list, supply that resource’s members as the subject of assessment.

## Bloom describing Bloom

Consider this Markdown passage about the [flora component interface](component.md):

```markdown
When two checks disagree, we want to know what each one saw. The host lends
each check a context so its observations can be associated with that check.

:::{bloom} wasm.wit
wit flora-contract {
    package bloom:flora;

    interface verification {
        resource check-context;
    }
}
:::
```

`wasm.wit` chooses the grammar. `flora-contract` names one Bloom declaration, and `bloom:flora` names the WIT package it describes. The concrete fragment lets a verifier look for the `check-context` resource. The surrounding rationale explains why the resource exists. Checking the borrowing guarantee also requires inspecting the `check` signature.

A `.wit` file could identify the declaration with a comment such as `// bloom: flora-contract`. That spelling is illustrative. The verifier first resolves the correspondence, then checks the content. For example, changing the Bloom resource specification to `resource check-context { ''operations for gathering evidence during this check'' }` would give the verifier a question about those operations. The Bytecode Alliance’s [Tree-sitter WIT grammar](https://github.com/bytecodealliance/tree-sitter-wit) is a starting point for the concrete syntax.

This example describes part of Bloom’s interface using Bloom itself. Anchor Book suggests another possibility: an anchor already names a property, cites its authority, and carries criteria. An Anchor Book flora could give an anchor a varietal and expose its authority references as labeled links. How its criteria would participate in Bloom verification is an open design question.
