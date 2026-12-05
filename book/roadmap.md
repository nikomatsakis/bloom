# Roadmap

The first design question is how a Rust-defined criterion consumes a field assignment shared by multiple prose entries. The [field assignment for `Character`](verifying-character.md#assigning-fields-and-assessing-intent) gives us a case to work backwards from. Implementation milestones are open for discussion.

Implementation of [project configuration, flora builds, and lockfile synchronization](configuration-and-build.md) is deferred until a build milestone is agreed.

Implementation of [Rust comment sections](program.md#writing-declarations-in-rust-comments), including `.rs` discovery, comment extraction, and source-location mapping, is deferred until a source-reading milestone is agreed. Its completion must cover `A-rust-comment-declarations` and the extended `A-project-configuration` and `A-project-sources` criteria.
