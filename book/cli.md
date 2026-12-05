# Using the Bloom executable

The `bloom` executable serves people reading a project through mdBook and agents working on its evidence. Each entry point operates on the [Bloom project](configuration-and-build.md).

> **`A-bloom-entry-points`**: **One executable supports mdBook, MCP, and evidence authoring**
> Property: `bloom` exposes an mdBook plugin, an MCP server, and commands to inspect and author evidence. Its help gives a high-level introduction, its MCP help provides the agent configuration, and its skill command prints instructions for agents.
> Authority: `R-bloom-entry-points`
> - Criterion `mdbook` [test]: Configure mdBook to run `bloom mdbook` as its plugin. Build a chapter containing a Bloom directive and check that the resulting chapter includes the declaration.
> - Criterion `mcp` [test]: Extract the installation JSON from `bloom mcp --help`, parse it, and launch the configured server command from it. An MCP client can initialize a session with the resulting `bloom mcp` process.
> - Criterion `evidence` [test]: On a project with multiple criteria awaiting evidence, inspect their status, run `bloom evidence author --all`, and inspect status again. Check that authoring covered all eligible criteria and that status agrees with the evidence produced.
> - Criterion `guidance` [test]: Run `bloom --help` and check that a reader can find the entry points below. Run `bloom skill` and check that it gives an agent instructions for inspecting and authoring evidence in a project.

| Command | Intended use |
| --- | --- |
| `bloom --help` | Get high-level instructions and find the command for a task. |
| `bloom build` | Build the project’s configured flora as WebAssembly components. |
| `bloom mdbook` | Run Bloom as an mdBook plugin. |
| `bloom mcp` | Start Bloom’s Model Context Protocol server. |
| `bloom mcp --help` | Get the JSON configuration for installing the server in an agent. |
| `bloom evidence status` | Inspect the current state of evidence for the project’s criteria. |
| `bloom evidence author --all` | Author evidence for all eligible criteria in the project. |
| `bloom skill` | Print agent-specific instructions for working with Bloom. |
