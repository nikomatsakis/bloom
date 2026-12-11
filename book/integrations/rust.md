# Rust integration

To check a project as part of `cargo test`, use [Testing a Bloom project](rust-testing.md). The `bloom-test` adapter runs the Bloom executable and reports failures through the test framework.

To build a flora in Rust, use [Writing flora with the Rust SDK](rust-sdk.md). The SDK exposes declaration and criterion operations and typed access to host services.

The language used to implement a flora is independent of the language or notation it specifies. A Rust implementation can provide Mermaid kinds, for example. The [Rust flora](../character.md) instead defines Bloom declarations that specify Rust code.
