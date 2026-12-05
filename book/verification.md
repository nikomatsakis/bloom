# What does it mean to verify a program?

Bloom represents a program in the [trust-but-verify](https://crates.io/crates/trust-but-verify) graph. Each declaration corresponds to one node. A labeled link from one declaration to another becomes an edge with that label. The validation criteria supplied by the varietal become trust-but-verify criteria for the declaration.

> **`A-declaration-graph`**: **The trust-but-verify graph preserves declarations, labeled links, and criteria**
> Property: Each Bloom declaration corresponds to one trust-but-verify node. Each labeled link becomes an edge from the source declaration's node to the target declaration's node with the same label. Each validation criterion applies to its declaration in trust-but-verify. This holds for the original declaration and for every form reached through blossoming.
> Authority: `R-verification-graph`
> - Criterion `nodes` [test]: Map two distinct declarations of the same varietal, one with several criteria. Check that each declaration maps to exactly one node and that the two nodes are distinct.
> - Criterion `labeled-edges` [test]: Map two differently labeled links between the same declarations. Check both resulting edges for the expected source, target, and label.
> - Criterion `criteria` [test]: Map declarations with different sets of criteria. Inspect the trust-but-verify criteria for each node and compare them with the criteria for its declaration.
> - Criterion `verify-every-form` [test]: Let A blossom into B and C, and B into D. Give each form a distinguishable criterion. Make the criteria for A and D fail and those for B and C pass. Verify the program and check that all four results are present on their respective nodes.

A single node can have several criteria. In the Rust flora, finding the implementation of `Character` and checking its field coverage are distinct questions about the same declaration. The Rust flora defines what counts as a match in each case.

A criterion can have a Markdown translation suitable for an LLM prompt. A flora can check a concrete condition directly in code and ask a model to assess a criterion that depends on the meaning of prose. [Verifying `Character`](verifying-character.md) shows both in one declaration.

## Verifying blossoms

Bloom checks each declaration’s criteria on that declaration’s unblossomed form. If its varietal also supplies a blossom rule, Bloom applies the rule and follows the same process for each resulting declaration. For example, if A blossoms into B and C, and B blossoms into D, then A, B, C, and D all coexist in the graph. B has its own criteria even though it is both a product of A and the source of D. A failed criterion on A leaves B, C, and D with their own checks and results.
