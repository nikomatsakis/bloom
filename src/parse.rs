use anyhow::Context;
use tree_sitter::{Node, Parser};

use crate::bloom_map::*;

/// Types that get "unwrapped" to their inner type in pattern simplification.
/// `&Card`, `Box<Card>`, `Arc<Card>`, `Rc<Card>` all simplify to `Card`.
const WRAPPER_TYPES: &[&str] = &["Box", "Arc", "Rc"];

pub fn parse_bloom(source: &str) -> anyhow::Result<Vec<Item>> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .context("failed to set tree-sitter language")?;

    let tree = parser
        .parse(source, None)
        .context("tree-sitter parse failed")?;
    let root = tree.root_node();

    extract_items(root, source)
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

    /// Helper: parse source and register into a BloomMap.
    fn parse_and_register(source: &str) -> BloomMap {
        let items = parse_bloom(source).unwrap();
        let mut map = BloomMap::new();
        map.add_file("test.bloom", source, items);
        map
    }

    #[test]
    fn parse_struct() {
        let src = "struct Foo { x: u32, y: String }";
        let map = parse_and_register(src);

        assert_eq!(map.items().len(), 1);
        assert_eq!(map.items()[0].name(), Some("Foo"));
        assert!(matches!(&map.items()[0].kind, ItemKind::Struct { name } if name == "Foo"));
        assert!(map.source_text(&map.items()[0]).starts_with("struct Foo"));
    }

    #[test]
    fn parse_enum() {
        let src = "enum Color { Red, Green, Blue }";
        let map = parse_and_register(src);

        assert_eq!(map.items().len(), 1);
        assert_eq!(map.items()[0].name(), Some("Color"));
        assert!(matches!(&map.items()[0].kind, ItemKind::Enum { name } if name == "Color"));
    }

    #[test]
    fn parse_function() {
        let src = "fn greet(name: &str) -> String { /* say hello to the person */ }";
        let map = parse_and_register(src);

        assert_eq!(map.items().len(), 1);
        assert_eq!(map.items()[0].name(), Some("greet"));
        assert!(map.source_text(&map.items()[0]).contains("say hello"));
    }

    #[test]
    fn parse_impl_block() {
        let map = parse_and_register(
            r#"
impl Card {
    fn judge(&self, response: &str) -> bool {
        /* check if response matches */
    }
}
"#,
        );
        assert_eq!(map.items().len(), 1);
        assert_eq!(map.items()[0].children.len(), 1);
        assert_eq!(map.items()[0].children[0].name(), Some("judge"));

        // Both items should be findable by ID
        assert!(map.get(map.items()[0].id).is_some());
        assert!(map.get(map.items()[0].children[0].id).is_some());
        assert!(map.find_by_name("judge").is_some());
    }

    #[test]
    fn parse_trait_impl() {
        let map = parse_and_register(
            r#"
impl Display for Card {
    fn fmt(&self) -> String {
        /* format the card */
    }
}
"#,
        );
        assert_eq!(map.items().len(), 1);
        let impl_item = &map.items()[0];
        if let ItemKind::Impl {
            trait_name,
            self_type,
        } = &impl_item.kind
        {
            assert!(trait_name.is_some());
            assert_eq!(
                self_type.pattern,
                TypePattern::Name("Card".to_string(), vec![])
            );
        } else {
            panic!("expected Impl");
        }
        assert_eq!(impl_item.children.len(), 1);
        assert_eq!(impl_item.children[0].name(), Some("fmt"));
    }

    #[test]
    fn type_simplification_reference() {
        let map = parse_and_register("impl Foo for &Card {}");

        let impl_item = &map.items()[0];
        if let ItemKind::Impl { self_type, .. } = &impl_item.kind {
            assert_eq!(
                self_type.pattern,
                TypePattern::Name("Card".to_string(), vec![])
            );
        } else {
            panic!("expected Impl");
        }
    }

    #[test]
    fn type_simplification_box() {
        let map = parse_and_register("impl Foo for Box<Card> {}");

        let impl_item = &map.items()[0];
        if let ItemKind::Impl { self_type, .. } = &impl_item.kind {
            assert_eq!(
                self_type.pattern,
                TypePattern::Name("Card".to_string(), vec![])
            );
        } else {
            panic!("expected Impl");
        }
    }

    #[test]
    fn type_generics_preserved() {
        let map = parse_and_register("impl Foo for HashMap<String, Card> {}");

        let impl_item = &map.items()[0];
        if let ItemKind::Impl { self_type, .. } = &impl_item.kind {
            assert_eq!(
                self_type.pattern,
                TypePattern::Name(
                    "HashMap".to_string(),
                    vec![
                        TypePattern::Name("String".to_string(), vec![]),
                        TypePattern::Name("Card".to_string(), vec![]),
                    ]
                )
            );
        } else {
            panic!("expected Impl");
        }
    }

    #[test]
    fn parse_trait() {
        let map = parse_and_register(
            r#"
trait Reviewable {
    fn review(&self) -> String {
        /* review this item */
    }
}
"#,
        );
        assert_eq!(map.items().len(), 1);
        assert_eq!(map.items()[0].name(), Some("Reviewable"));
        assert_eq!(map.items()[0].children.len(), 1);
        assert_eq!(map.items()[0].children[0].name(), Some("review"));
    }

    #[test]
    fn parse_full_program() {
        let src = std::fs::read_to_string("examples/flashcards.bloom").unwrap();
        let map = {
            let items = parse_bloom(&src).unwrap();
            let mut map = BloomMap::new();
            map.add_file("examples/flashcards.bloom", &src, items);
            map
        };

        // Verify key items are findable
        assert!(map.find_by_name("Card").is_some());
        assert!(map.find_by_name("CardRecord").is_some());
        assert!(map.find_by_name("CardResult").is_some());
        assert!(map.find_by_name("judge").is_some());
        assert!(map.find_by_name("hint").is_some());
        assert!(map.find_by_name("quiz").is_some());
        assert!(map.find_by_name("main").is_some());

        // Verify source text retrieval
        let card = map.find_by_name("Card").unwrap();
        assert!(map.source_text(card).starts_with("struct Card"));
    }
}
