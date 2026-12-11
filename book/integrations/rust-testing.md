# Testing a Bloom project from Rust

Add the test adapter to your project:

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

Run `cargo test --test bloom`. A failed Bloom check fails the test and preserves its diagnostics. You can use this integration without writing a flora or using the flora SDK.


> **`A-rust-test-adapter`**: **Rust tests run the same project check through a small CLI launcher**
> Property: `bloom_test::check()` locates the calling Cargo package’s enclosing `Bloom.toml` and runs `bloom check` for that project. The `bloom-test` crate supplies an exact compatible CLI release. It uses a matching executable already available or installs that release into a Bloom-managed tool cache. It fails the test on installation, launch, or check failure, preserving actionable diagnostics. It does not embed the verifier or silently update the project’s evidence.
> Authority: `R-bloom-entry-points`; `R-verification-workflow`
> - Criterion `existing-tool` [test]: With the required CLI on the executable path and the network unavailable, run the adapter without installation. Compare its result with running that CLI directly against the same project.
> - Criterion `missing-tool` [test]: With no matching CLI, use a controlled installer to populate an empty managed cache. Run the installed exact release. A second invocation reuses it without installation.
> - Criterion `wrong-version` [test]: Put a different CLI release on the executable path. Select or install the required release without replacing the user's executable.
> - Criterion `failures` [test]: Exercise unavailable network with an empty cache, installer failure, an executable that cannot launch, and a failed project check. Each fails the Rust test with its cause; none skips the check or reports success.
> - Criterion `concurrent-install` [test]: Start two tests requiring the same uncached CLI. Ensure neither executes a partially installed tool and both either use the complete installation or report the installation failure.
> - Criterion `workspace-project` [test]: Run a test for a workspace member with a `Bloom.toml` at the workspace root, then with one beside the member's manifest. Select the nearest enclosing Bloom project in each case, independently of the shell's original working directory.

The call has the public shape `pub fn check()`: a successful check returns; any failure panics with the CLI or installation diagnostics so Cargo reports a failed test. The launcher uses Cargo’s package manifest directory to find the project. The crate release records its required CLI version, so an unrelated global update cannot silently change the checker used by a locked test dependency.

The managed installation lives outside the source tree and does not replace a global `bloom`. Installation is serialized for the same version and becomes usable only when complete. In CI or an offline environment, preinstall the required CLI or populate the managed cache before running the tests. An empty cache without installation access is an explicit failure.

The test adapter and a direct invocation of the same CLI use the same [verification semantics](../verification.md#evidence-and-checking). Both report unestablished obligations; evidence authoring remains an explicit separate command.
