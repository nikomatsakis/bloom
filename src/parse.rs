use anyhow::Context;
use tree_sitter::{Node, Parser};

use crate::bloom_map::*;

/// Types that get "unwrapped" to their inner type in pattern simplification.
/// `&Card`, `Box<Card>`, `Arc<Card>`, `Rc<Card>` all simplify to `Card`.
const WRAPPER_TYPES: &[&str] = &["Box", "Arc", "Rc"];

pub fn parse_bloom(source: &str) -> anyhow::Result<BloomMap> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .context("failed to set tree-sitter language")?;

    let tree = parser.parse(source, None).context("tree-sitter parse failed")?;
    let root = tree.root_node();

    let items = extract_items(root, source)?;

    Ok(BloomMap {
        source: source.to_string(),
        items,
    })
}

fn node_text<'a>(node: Node, source: &'a str) -> &'a str {
    &source[node.start_byte()..node.end_byte()]
}

fn node_span(node: Node) -> std::ops::Range<usize> {
    node.start_byte()..node.end_byte()
}

/// Extract all top-level items from a node's children.
fn extract_items(parent: Node, source: &str) -> anyhow::Result<Vec<Item>> {
    let mut items = Vec::new();
    let mut cursor = parent.walk();
    for child in parent.children(&mut cursor) {
        if let Some(item) = extract_item(child, source)? {
            items.push(item);
        }
    }
    Ok(items)
}

/// Try to extract an Item from a tree-sitter node.
fn extract_item(node: Node, source: &str) -> anyhow::Result<Option<Item>> {
    match node.kind() {
        "struct_item" => {
            let name = node
                .child_by_field_name("name")
                .context("struct missing name")?;
            Ok(Some(Item {
                kind: ItemKind::Struct {
                    name: node_text(name, source).to_string(),
                },
                span: node_span(node),
                children: Vec::new(),
            }))
        }

        "enum_item" => {
            let name = node
                .child_by_field_name("name")
                .context("enum missing name")?;
            Ok(Some(Item {
                kind: ItemKind::Enum {
                    name: node_text(name, source).to_string(),
                },
                span: node_span(node),
                children: Vec::new(),
            }))
        }

        "function_item" => {
            let name = node
                .child_by_field_name("name")
                .context("function missing name")?;
            Ok(Some(Item {
                kind: ItemKind::Fn {
                    name: node_text(name, source).to_string(),
                },
                span: node_span(node),
                children: Vec::new(),
            }))
        }

        "trait_item" => {
            let name = node
                .child_by_field_name("name")
                .context("trait missing name")?;
            let children = extract_body_items(node, source)?;
            Ok(Some(Item {
                kind: ItemKind::Trait {
                    name: node_text(name, source).to_string(),
                },
                span: node_span(node),
                children,
            }))
        }

        "impl_item" => {
            let type_node = node
                .child_by_field_name("type")
                .context("impl missing type")?;
            let self_type = extract_type(type_node, source);

            let trait_name = node
                .child_by_field_name("trait")
                .map(|n| extract_type(n, source));

            let children = extract_body_items(node, source)?;

            Ok(Some(Item {
                kind: ItemKind::Impl {
                    trait_name,
                    self_type,
                },
                span: node_span(node),
                children,
            }))
        }

        _ => Ok(None),
    }
}

/// Extract child items from an impl or trait body (declaration_list).
fn extract_body_items(node: Node, source: &str) -> anyhow::Result<Vec<Item>> {
    match node.child_by_field_name("body") {
        Some(body) => extract_items(body, source),
        None => Ok(Vec::new()),
    }
}

/// Extract a Type from a tree-sitter type node.
fn extract_type(node: Node, source: &str) -> Type {
    Type {
        pattern: extract_type_pattern(node, source),
        span: node_span(node),
    }
}

/// Extract a simplified TypePattern from a tree-sitter type node.
fn extract_type_pattern(node: Node, source: &str) -> TypePattern {
    match node.kind() {
        "type_identifier" | "primitive_type" => {
            TypePattern::Name(node_text(node, source).to_string(), Vec::new())
        }

        "scoped_type_identifier" => {
            // e.g., std::collections::HashMap — use the full text as the name
            TypePattern::Name(node_text(node, source).to_string(), Vec::new())
        }

        "generic_type" => {
            let type_node = node.child_by_field_name("type");
            let type_args_node = node.child_by_field_name("type_arguments");

            let name = type_node
                .map(|n| node_text(n, source).to_string())
                .unwrap_or_else(|| node_text(node, source).to_string());

            let args: Vec<TypePattern> = type_args_node
                .map(|args| {
                    let mut cursor = args.walk();
                    args.children(&mut cursor)
                        .filter(|c| c.is_named() && c.kind() != "lifetime")
                        .map(|c| extract_type_pattern(c, source))
                        .collect()
                })
                .unwrap_or_default();

            // Unwrap wrapper types: Box<T>, Arc<T>, Rc<T> → T
            if WRAPPER_TYPES.contains(&name.as_str()) && args.len() == 1 {
                return args.into_iter().next().unwrap();
            }

            TypePattern::Name(name, args)
        }

        "reference_type" => {
            // &T or &mut T → just T's pattern
            match node.child_by_field_name("type") {
                Some(inner) => extract_type_pattern(inner, source),
                None => TypePattern::Other(node_text(node, source).to_string()),
            }
        }

        "tuple_type" => {
            let mut cursor = node.walk();
            let elements: Vec<TypePattern> = node
                .children(&mut cursor)
                .filter(|c| c.is_named())
                .map(|c| extract_type_pattern(c, source))
                .collect();
            TypePattern::Tuple(elements)
        }

        // Anything we don't handle specifically
        _ => TypePattern::Other(node_text(node, source).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use expect_test::{expect, expect_file};

    fn check(source: &str, expected: expect_test::Expect) {
        let map = parse_bloom(source).unwrap();
        expected.assert_debug_eq(&map);
    }

    #[test]
    fn parse_struct() {
        check(
            "struct Foo { x: u32, y: String }",
            expect![[r#"
                BloomMap {
                    source: "struct Foo { x: u32, y: String }",
                    items: [
                        Item {
                            kind: Struct {
                                name: "Foo",
                            },
                            span: 0..32,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_enum() {
        check(
            "enum Color { Red, Green, Blue }",
            expect![[r#"
                BloomMap {
                    source: "enum Color { Red, Green, Blue }",
                    items: [
                        Item {
                            kind: Enum {
                                name: "Color",
                            },
                            span: 0..31,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_function() {
        check(
            "fn greet(name: &str) -> String { /* say hello to the person */ }",
            expect![[r#"
                BloomMap {
                    source: "fn greet(name: &str) -> String { /* say hello to the person */ }",
                    items: [
                        Item {
                            kind: Fn {
                                name: "greet",
                            },
                            span: 0..64,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_impl_block() {
        check(
            r#"
impl Card {
    fn judge(&self, response: &str) -> bool {
        /* check if response matches */
    }
}
            "#,
            expect![[r#"
                BloomMap {
                    source: "\nimpl Card {\n    fn judge(&self, response: &str) -> bool {\n        /* check if response matches */\n    }\n}\n            ",
                    items: [
                        Item {
                            kind: Impl {
                                trait_name: None,
                                self_type: Type {
                                    pattern: Name(
                                        "Card",
                                        [],
                                    ),
                                    span: 6..10,
                                },
                            },
                            span: 1..106,
                            children: [
                                Item {
                                    kind: Fn {
                                        name: "judge",
                                    },
                                    span: 17..104,
                                    children: [],
                                },
                            ],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_trait_impl() {
        check(
            r#"
impl Display for Card {
    fn fmt(&self) -> String {
        /* format the card */
    }
}
            "#,
            expect![[r#"
                BloomMap {
                    source: "\nimpl Display for Card {\n    fn fmt(&self) -> String {\n        /* format the card */\n    }\n}\n            ",
                    items: [
                        Item {
                            kind: Impl {
                                trait_name: Some(
                                    Type {
                                        pattern: Name(
                                            "Display",
                                            [],
                                        ),
                                        span: 6..13,
                                    },
                                ),
                                self_type: Type {
                                    pattern: Name(
                                        "Card",
                                        [],
                                    ),
                                    span: 18..22,
                                },
                            },
                            span: 1..92,
                            children: [
                                Item {
                                    kind: Fn {
                                        name: "fmt",
                                    },
                                    span: 29..90,
                                    children: [],
                                },
                            ],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn type_simplification_reference() {
        // &Card should simplify to Card
        check(
            "impl Foo for &Card {}",
            expect![[r#"
                BloomMap {
                    source: "impl Foo for &Card {}",
                    items: [
                        Item {
                            kind: Impl {
                                trait_name: Some(
                                    Type {
                                        pattern: Name(
                                            "Foo",
                                            [],
                                        ),
                                        span: 5..8,
                                    },
                                ),
                                self_type: Type {
                                    pattern: Name(
                                        "Card",
                                        [],
                                    ),
                                    span: 13..18,
                                },
                            },
                            span: 0..21,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn type_simplification_box() {
        // Box<Card> should simplify to Card
        check(
            "impl Foo for Box<Card> {}",
            expect![[r#"
                BloomMap {
                    source: "impl Foo for Box<Card> {}",
                    items: [
                        Item {
                            kind: Impl {
                                trait_name: Some(
                                    Type {
                                        pattern: Name(
                                            "Foo",
                                            [],
                                        ),
                                        span: 5..8,
                                    },
                                ),
                                self_type: Type {
                                    pattern: Name(
                                        "Card",
                                        [],
                                    ),
                                    span: 13..22,
                                },
                            },
                            span: 0..25,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn type_generics_preserved() {
        // HashMap<String, Card> keeps its generics
        check(
            "impl Foo for HashMap<String, Card> {}",
            expect![[r#"
                BloomMap {
                    source: "impl Foo for HashMap<String, Card> {}",
                    items: [
                        Item {
                            kind: Impl {
                                trait_name: Some(
                                    Type {
                                        pattern: Name(
                                            "Foo",
                                            [],
                                        ),
                                        span: 5..8,
                                    },
                                ),
                                self_type: Type {
                                    pattern: Name(
                                        "HashMap",
                                        [
                                            Name(
                                                "String",
                                                [],
                                            ),
                                            Name(
                                                "Card",
                                                [],
                                            ),
                                        ],
                                    ),
                                    span: 13..34,
                                },
                            },
                            span: 0..37,
                            children: [],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_trait() {
        check(
            r#"
trait Reviewable {
    fn review(&self) -> String {
        /* review this item */
    }
}
            "#,
            expect![[r#"
                BloomMap {
                    source: "\ntrait Reviewable {\n    fn review(&self) -> String {\n        /* review this item */\n    }\n}\n            ",
                    items: [
                        Item {
                            kind: Trait {
                                name: "Reviewable",
                            },
                            span: 1..91,
                            children: [
                                Item {
                                    kind: Fn {
                                        name: "review",
                                    },
                                    span: 24..89,
                                    children: [],
                                },
                            ],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_full_program() {
        let src = std::fs::read_to_string("examples/flashcards.bloom").unwrap();
        let map = parse_bloom(&src).unwrap();
        expect_file!["../tests/expect/flashcards.txt"].assert_debug_eq(&map);
    }
}
