//! Bloom: a modeling language that looks like Rust with implementation details
//! replaced by natural-language `/* */` blocks, executed via an LLM interpreter.
//!
//! See [`crate::parse`] for the tree-sitter–based parser, [`crate::bloom_map`] for
//! the item map / ID assignment, and [`crate::interpret`] for the LLM-backed
//! interpreter.

pub mod bloom_map;
pub mod interpret;
pub mod parse;
