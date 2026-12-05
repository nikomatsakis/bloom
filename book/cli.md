# Using the Bloom executable

The `bloom` executable serves people reading a project through mdBook and agents working on its evidence. Each entry point operates on the [Bloom project](configuration-and-build.md).

> **`A-bloom-entry-points`**: **One executable supports checking, presentation, MCP, and evidence authoring**
> Property: `bloom` exposes an mdBook plugin, an MCP server, and commands to check declarations and inspect and author evidence, with a small Rust test adapter that invokes the CLI. Its help gives a high-level introduction, its MCP help provides the agent configuration, and its skill command prints instructions for agents.
> Authority: `R-bloom-entry-points`
> - Criterion `mdbook` [test]: Configure mdBook to run `bloom mdbook` as its plugin. Build a chapter containing a Bloom directive and check that the resulting chapter includes the declaration’s presentation and required page resources, as specified by `A-mdbook-presentation`.
> - Criterion `mcp` [test]: Extract the installation JSON from `bloom mcp --help`, parse it, and launch the configured server command from it. An MCP client can initialize a session with the resulting `bloom mcp` process.
> - Criterion `evidence` [test]: On a project with multiple criteria awaiting evidence, inspect their status, run `bloom evidence author --all`, and inspect status again. Check that authoring covered all eligible criteria and that status agrees with the evidence produced.
> - Criterion `guidance` [test]: Run `bloom --help` and check that a reader can find the entry points below. Run `bloom skill` and check that it gives an agent instructions for inspecting and authoring evidence in a project.

| Command | Intended use |
| --- | --- |
| `bloom --help` | Get high-level instructions and find the command for a task. |
| `bloom check` | Check the project’s declarations and evidence; fail if obligations are not established. |
| `bloom build` | Build the project’s configured flora as WebAssembly components. |
| `bloom mdbook` | Run Bloom as an mdBook plugin. |
| `bloom mcp` | Start Bloom’s Model Context Protocol server. |
| `bloom mcp --help` | Get the JSON configuration for installing the server in an agent. |
| `bloom evidence status` | Inspect the current state of evidence for the project’s criteria. |
| `bloom evidence author --all` | Author evidence for all eligible criteria in the project. |
| `bloom skill` | Print agent-specific instructions for working with Bloom. |

## Checking a project

> **`A-cli-check`**: **The check command reports obligations and fails when they are not established**
> Property: From a project directory, `bloom check` finds the enclosing `Bloom.toml`, prepares its selected flora using the project build and lockfile rules, discovers the project declarations, and checks all their criteria. It exits zero only for a completed check with every applicable criterion satisfied. Diagnostics identify the affected declaration, criterion, source location where available, and evidence or tool failure. It does not author evidence.
> Authority: `R-bloom-entry-points`; `R-verification-workflow`
> - Criterion `clean-project` [test]: Check a project with `Bloom.toml`, a core requirement, and no generated `target/bloom/`. Discover and assess the requirement without requiring the user to run a separate build command.
> - Criterion `exit-status` [test]: Exercise satisfied, unsatisfied, and inconclusive criteria, then a malformed source and a tool failure. Return zero only for the completed satisfied case; report the cause in every failing case.
> - Criterion `project-root` [test]: Run from the manifest directory and a subdirectory with no intervening manifest. Check the same project. Run without an enclosing manifest and report the missing project instead of checking an empty program.

`bloom evidence status` lists obligations and the applicability of their recorded evidence and assessments. It distinguishes a current satisfied result from an unassessed candidate or an assessment needing refresh. It is an inspection command, not a substitute for `bloom check`.

`bloom evidence author --all` prepares candidate evidence for all eligible criteria in the selected project. It reports which evidence files it creates or updates and which obligations remain unsupported. The author can review the changes before checking them.

## Checking from a Rust test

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

The test adapter and a direct invocation of the same CLI use the same [verification semantics](verification.md#evidence-and-checking). Both report unestablished obligations; evidence authoring remains an explicit separate command.
