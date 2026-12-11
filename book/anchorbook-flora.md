# Anchorbook declarations

The Anchorbook flora supplies `anchor`, `requirement`, and `decision` declaration kinds. Each accepts Markdown using `grammar :markdown*`. The flora interprets that Markdown to extract the record's structure; the grammar does not encode the Anchor Book schema. Anchorbook requirements are authority records, distinct from core's general prose obligation `req`.

> **`A-anchorbook-records`**: **Anchorbook declarations retain record identity and verification obligations**
> Property: The flora interprets Markdown records as anchors, requirements, and decisions, preserving their names and contents. An anchor exposes its written verification criteria and a `well-formed` criterion that resolves authority references and requires the appropriate Anchorbook flora and authority kind. Authority references form links to those declarations. Parsing and rendering do not establish satisfaction or replace executable test/proof obligations with agent judgment.
> Authority: `R-anchorbook-vocabulary`; `R-declaration-links`; `R-verification-workflow`
> - Criterion `record-content` [test]: Instantiate one record of each kind from Markdown and inspect its identity, name, contents, and presentation. Preserve anchor properties, authority references, criterion identifiers, and required verification methods.
> - Criterion `authority-resolution` [test]: Assess an anchor with valid requirement and decision authorities, a missing authority, duplicate same-named authorities, and a uniquely named declaration of the wrong flora or kind. Only the valid authorities pass `well-formed`; explicit paths disambiguate otherwise duplicated names.
> - Criterion `written-criteria` [test]: Expose an anchor with two written criteria and `well-formed`. Passing well-formedness leaves the written criteria unestablished until their required executable evidence is verified. Preserve a proof obligation rather than substituting a natural-language assessment.
> - Criterion `no-implicit-success` [test]: Parse and render an anchor whose implementation violates its property. Neither operation marks its criteria satisfied or writes successful evidence.

## Markdown carries the record

An anchor can keep its existing record syntax inside a Bloom section:

```text
:::{bloom} anchor
> **`A-example`**: **An example property**
> Property: The described behavior holds.
> Authority: `R-example`
> - Criterion `behavior` [test]: Exercise the behavior and check its outcome.
:::
```

Here `anchor` selects the anchor kind when unambiguous in the available vocabulary. The flora parses the Markdown and extracts `A-example`, its property, authority reference, and criterion. Requirement and decision sections work the same way with their respective selectors. The host retains generic declaration identity and source information; it does not need to understand Anchor Book records itself.

## Resolving authority

An anchor's `well-formed` criterion uses the [Bloom context](component.md#bloom-context-and-declaration-views) to resolve each authority. A bare name such as `R-foo-bar` must have exactly one definition across the project. An explicit `book/requirements.md:R-foo-bar` chooses a particular definition. The returned host-owned declaration view exposes flora and kind, allowing the anchor flora to require a requirement or decision from Anchorbook.

Missing, ambiguous, or wrong-kind authorities fail this criterion. They are not automatically generic loading errors. Markdown that cannot be interpreted as any record can fail instantiation; once an anchor can be constructed, semantic authority checks belong to `well-formed`. Successful resolution records authority links without proving that the authority justifies the property or that the property's criteria hold.

The mapping of written test/proof evidence into assessment implementations must preserve the existing verification contracts. Record identifiers cannot silently collide with the reserved `well-formed` criterion; the precise collision diagnostic remains to be specified.
