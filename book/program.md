# What is a Bloom program?

Bloom supports **spec-driven development**: writing down what must be true of a system, then checking that the system satisfies those expectations.

A Bloom project brings together declarations and the artifacts they describe. Bloom declarations can appear just about anywhere in your project: `.bloom` files, markdown docs (e.g., in an mdbook), or in your source code.

Wherever it appears, a Bloom **declaration** specifies *something* that must be true: about code, a diagram, an interface, or even another part of the specification. Declarations can constrain one another, and they need not specify every detail. Many choices can live only in the implementation.

> **`A-declaration-obligations`**: **A declaration creates obligations whose satisfaction must be checked**
> Property: Each declaration contributes the verification criteria defined by its kind. Parsing a declaration or writing evidence does not establish those criteria. Bloom reports whether checking establishes each obligation, including when it cannot reach a conclusion.
> Authority: `R-verification-workflow`
> - Criterion `requirement-evidence` [test]: Discover a named requirement with no supporting evidence and report its obligation as unestablished. Author evidence and show that it is assessed before the obligation can pass. Reject evidence that merely repeats the requirement.
> - Criterion `failed-obligation` [test]: Check a structured declaration whose implementation violates one criterion. Report that criterion and return failure even when its other criteria pass. An inconclusive assessment also prevents success.

> **`A-specification-latitude`**: **Declarations leave choices open within their stated constraints**
> Property: A declaration constrains the properties it expresses according to its kind. Implementations can differ in unspecified choices while meeting the same criteria. Explicit coverage rules, such as a Rust struct accounting for every field unless it ends with `..`, remain constraints.
> Authority: `R-specification-latitude`; `R-field-coverage`
> - Criterion `alternative-representations` [test]: Give the `account_ids` field below a map implementation and a vector-of-pairs implementation. With evidence that each implements the described mapping, accept both. Reject a representation whose values do not represent AWS account IDs.
> - Criterion `explicit-coverage` [test]: Add an unrelated cache field to a conforming implementation of `Configuration`. Reject it under the exhaustive declaration below; accept it when the declaration adds trailing `..`, while continuing to reject a missing `telemetry` field.

> **`A-development-workflow`**: **Authors can check declarations through the CLI and their test suite**
> Property: `bloom check` checks the project’s declarations against their subjects and supporting evidence. `bloom_test::check()` runs that same check for a Rust project and fails its test when the check fails. Neither entry point silently authors evidence to make the check pass.
> Authority: `R-bloom-entry-points`; `R-verification-workflow`
> - Criterion `equivalent-results` [test]: Run both entry points against a project with satisfied criteria, then against the same project with a violated requirement. Observe CLI success and test success in the first case, and CLI failure and test failure in the second.
> - Criterion `check-preserves-evidence` [test]: Run each entry point with missing or invalid evidence. Check that it reports the affected obligations without creating or rewriting evidence files.

## Bloom declarations

Bloom declarations can take many shapes. A simple example is a **requirement**: a named declaration whose content is written in words.

```text
req config ''The program must store the user's configuration.''
```

Here, `req` introduces a requirement named `config`. Its body is an **intent**: prose enclosed in matching runs of two or more single quotes (e.g., `''do this''`). The body can contain Markdown.

Declarations can also be more prescriptive. On the extreme end, you can use syntax from your programming language to say "there should be a programming language item like this". But even there, you can also insert an *intent* to avoid specifying the grungy details:

```text
/// This Bloom declaration says that there must be a Rust
/// `struct` named `Configuration`. It also says what kind of
/// data should be in there.
pub struct Configuration {
    /// Is telemetry enabled?  
    ///
    /// Default: true.
    telemetry: bool,

    /// Mapping from directories to AWS account IDs.
    /// Here we use an intent to avoid being too prescriptive about how
    /// it is stored (BTreeMap? HashMap? Vector of pairs? whatever)
    account_ids: ''map from directory paths to AWS account IDs'',
    
    /// You can even just specify the vague kind of data
    /// and let the agent figure it out.
    ''list of pending tasks''
}
```

A function can likewise be specified with a Bloom declaration. Its signature uses Rust syntax, while its body contains intents and further Bloom declarations that constrain the implementation’s behavior. For example, you can describe configuration loading with an intent:

```text
fn load_configuration() -> Configuration {
  ''Load and return the configuration from the user's home directory
    if present. Otherwise, look in /etc. If neither location has a
    configuration file, return Configuration::default().''
}
```

This body is a specification, not an executable Rust function body. You can make a specification as precise as actual Rust code when needed, but normally it describes the behavior while leaving implementation choices open.

You can also express that flow as a diagram. Here the nested `flowchart` is another Bloom declaration, supplied by the Mermaid flora, that constrains the same function body:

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

Bloom provides a CLI tool called `bloom`. Run `bloom check` from your project to check its declarations. Bloom reads the sources configured in `Bloom.toml`, asks each declaration’s kind for its criteria, and assesses whether those criteria hold.

The declaration describes the expectation; **evidence** explains why the artifact satisfies it. Bloom uses trust-but-verify to check those explanations against the declarations and the artifacts they cite. Evidence files live with the project so an author can review them and check them again as the system changes. Writing an explanation is not enough: it must withstand the check.

For `Configuration`, the Rust flora identifies the corresponding struct, checks concrete fields such as `telemetry: bool`, and assesses whether the remaining fields satisfy the prose descriptions. The [Rust verification walkthrough](verifying-character.md) explains correspondence and field assignment. For the `config` requirement, evidence identifies the storage code and tests that demonstrate that configuration is retained.

### Start with one requirement

Create an empty `Bloom.toml` at your project root. The core flora is available without additional dependencies, and source discovery includes `.bloom` files by default. Save this as `requirements.bloom`, making the persistence expectation explicit:

```text
req config '''
The program must store the user's configuration.
Saved settings must remain available after an application restart.
'''
```

Then run:

```sh
bloom check
```

Bloom identifies the `config` requirement and reports that its satisfaction is not established. It cannot turn the sentence into a passing result just because the sentence exists.

Implement configuration storage, then ask Bloom to author supporting evidence:

```sh
bloom evidence author --all
bloom evidence status
bloom check
```

Evidence authoring examines the project and writes candidate evidence files. Review those files alongside the implementation. An explanation might cite the save and load functions and a test that saves a configuration, creates a fresh application instance, and reads the saved values back. If those artifacts establish the requirement, the check passes. If the implementation only keeps configuration in memory, an explanation claiming persistent storage does not make it pass.

Changing the implementation or the requirement can invalidate that evidence. For example, removing the storage write must prevent the same evidence from continuing to establish persistence. Update the code, declaration, or evidence according to the intended behavior, then check again. [Verification](verification.md) defines what a result means and how evidence is reassessed.

### Check as part of `cargo test`

For a Rust project, add the test adapter:

```sh
cargo add --dev bloom-test
```

Create `tests/bloom.rs`:

```rust,ignore
#[test]
fn bloom_specification() {
    bloom_test::check();
}
```

Now `cargo test --test bloom` checks the specification as part of the test suite. `bloom-test` is a small launcher: it locates a compatible `bloom` executable or installs the version it requires, then runs the check. A failed check fails the test and shows the diagnostics. The [CLI chapter](cli.md#checking-from-a-rust-test) defines tool installation and failure handling.

## Where to go next

Bloom is extensible: [flora define declaration kinds](flora.md), including their syntax, criteria, and presentation. The core flora supplies [`req` requirements](core.md); projects can build their own flora for their own vocabulary.

Declarations can live in [Bloom files, Markdown, or Rust comments](parsing.md). [`Bloom.toml`](configuration-and-build.md) selects the sources and flora. Embedded declarations have a [presentation](presentation.md), so the flowchart above can appear as a diagram in an mdBook while retaining its role in verification.
