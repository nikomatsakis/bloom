# Working on Bloom

Read [Specifying a character](character.md) for the design and its open questions. The project phase and section roles live in `anchorbook.toml`. The Markdown files under `book/` are the editable sources. The root `book.toml` configures mdBook.

From the repository root, install the Book tools and run the checks:

```sh
cargo install anchor-book --version '=0.1.1' --locked
cargo install mdbook --version '=0.5.4' --locked
anchorbook check --config anchorbook.toml
mdbook build
```

Open `target/anchorbook/index.html` to read the rendered book. The structural check and render exercise the Book. The examples describe the planned Bloom verifier.
