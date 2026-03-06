use anyhow::Context;
use tree_sitter::{Node, Parser};

use crate::program::*;

pub fn parse_bloom(source: &str) -> anyhow::Result<BloomProgram> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .context("failed to set tree-sitter language")?;

    let tree = parser.parse(source, None).context("tree-sitter parse failed")?;
    let root = tree.root_node();

    let mut program = BloomProgram {
        structs: Vec::new(),
        enums: Vec::new(),
        functions: Vec::new(),
        impl_blocks: Vec::new(),
    };

    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        match child.kind() {
            "struct_item" => program.structs.push(extract_struct(child, source)?),
            "enum_item" => program.enums.push(extract_enum(child, source)?),
            "impl_item" => program.impl_blocks.push(extract_impl(child, source)?),
            "function_item" => program.functions.push(extract_fn(child, source)?),
            _ => {}
        }
    }

    Ok(program)
}

fn node_text<'a>(node: Node, source: &'a str) -> &'a str {
    &source[node.start_byte()..node.end_byte()]
}

fn extract_struct(node: Node, source: &str) -> anyhow::Result<BloomStruct> {
    let name = node
        .child_by_field_name("name")
        .context("struct missing name")?;
    let name = node_text(name, source).to_string();

    let mut fields = Vec::new();
    if let Some(body) = node.child_by_field_name("body") {
        // body is a field_declaration_list
        let mut cursor = body.walk();
        for child in body.children(&mut cursor) {
            if child.kind() == "field_declaration" {
                fields.push(extract_field(child, source)?);
            }
        }
    }

    Ok(BloomStruct { name, fields })
}

fn extract_field(node: Node, source: &str) -> anyhow::Result<BloomField> {
    let name = node
        .child_by_field_name("name")
        .context("field missing name")?;
    let name = node_text(name, source).to_string();

    let ty = node
        .child_by_field_name("type")
        .context("field missing type")?;
    let ty = node_text(ty, source).to_string();

    Ok(BloomField { name, ty })
}

fn extract_enum(node: Node, source: &str) -> anyhow::Result<BloomEnum> {
    let name = node
        .child_by_field_name("name")
        .context("enum missing name")?;
    let name = node_text(name, source).to_string();

    let mut variants = Vec::new();
    if let Some(body) = node.child_by_field_name("body") {
        // body is an enum_variant_list
        let mut cursor = body.walk();
        for child in body.children(&mut cursor) {
            if child.kind() == "enum_variant" {
                variants.push(extract_variant(child, source)?);
            }
        }
    }

    Ok(BloomEnum { name, variants })
}

fn extract_variant(node: Node, source: &str) -> anyhow::Result<BloomVariant> {
    let name = node
        .child_by_field_name("name")
        .context("variant missing name")?;
    let name = node_text(name, source).to_string();

    // For now, only handle unit variants and tuple/struct variants
    let mut fields = Vec::new();
    if let Some(body) = node.child_by_field_name("body") {
        let mut cursor = body.walk();
        for child in body.children(&mut cursor) {
            if child.kind() == "field_declaration" {
                fields.push(extract_field(child, source)?);
            }
        }
    }

    Ok(BloomVariant { name, fields })
}

fn extract_impl(node: Node, source: &str) -> anyhow::Result<BloomImpl> {
    let type_node = node
        .child_by_field_name("type")
        .context("impl missing type")?;
    let type_name = node_text(type_node, source).to_string();

    let mut methods = Vec::new();
    if let Some(body) = node.child_by_field_name("body") {
        // body is a declaration_list
        let mut cursor = body.walk();
        for child in body.children(&mut cursor) {
            if child.kind() == "function_item" {
                methods.push(extract_fn(child, source)?);
            }
        }
    }

    Ok(BloomImpl { type_name, methods })
}

fn extract_fn(node: Node, source: &str) -> anyhow::Result<BloomFn> {
    let name = node
        .child_by_field_name("name")
        .context("function missing name")?;
    let name = node_text(name, source).to_string();

    let params = match node.child_by_field_name("parameters") {
        Some(params_node) => extract_params(params_node, source)?,
        None => Vec::new(),
    };

    let return_type = node
        .child_by_field_name("return_type")
        .map(|n| node_text(n, source).to_string());

    let body_node = node
        .child_by_field_name("body")
        .context("function missing body")?;
    let body = extract_body(body_node, source);

    Ok(BloomFn {
        name,
        params,
        return_type,
        body,
    })
}

fn extract_params(node: Node, source: &str) -> anyhow::Result<Vec<BloomParam>> {
    let mut params = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "parameter" => {
                let name = child
                    .child_by_field_name("pattern")
                    .context("parameter missing pattern")?;
                let name = node_text(name, source).to_string();

                let ty = child
                    .child_by_field_name("type")
                    .context("parameter missing type")?;
                let ty = node_text(ty, source).to_string();

                params.push(BloomParam { name, ty });
            }
            "self_parameter" => {
                params.push(BloomParam {
                    name: "self".to_string(),
                    ty: "Self".to_string(),
                });
            }
            _ => {}
        }
    }
    Ok(params)
}

fn extract_body(block: Node, source: &str) -> String {
    node_text(block, source).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use expect_test::{expect, expect_file};

    fn check(source: &str, expected: expect_test::Expect) {
        let p = parse_bloom(source).unwrap();
        expected.assert_debug_eq(&p);
    }

    #[test]
    fn parse_struct() {
        check(
            "struct Foo { x: u32, y: String }",
            expect![[r#"
                BloomProgram {
                    structs: [
                        BloomStruct {
                            name: "Foo",
                            fields: [
                                BloomField {
                                    name: "x",
                                    ty: "u32",
                                },
                                BloomField {
                                    name: "y",
                                    ty: "String",
                                },
                            ],
                        },
                    ],
                    enums: [],
                    functions: [],
                    impl_blocks: [],
                }
            "#]],
        );
    }

    #[test]
    fn parse_enum() {
        check(
            "enum Color { Red, Green, Blue }",
            expect![[r#"
                BloomProgram {
                    structs: [],
                    enums: [
                        BloomEnum {
                            name: "Color",
                            variants: [
                                BloomVariant {
                                    name: "Red",
                                    fields: [],
                                },
                                BloomVariant {
                                    name: "Green",
                                    fields: [],
                                },
                                BloomVariant {
                                    name: "Blue",
                                    fields: [],
                                },
                            ],
                        },
                    ],
                    functions: [],
                    impl_blocks: [],
                }
            "#]],
        );
    }

    #[test]
    fn parse_function_with_comment_body() {
        check(
            "fn greet(name: &str) -> String { /* say hello to the person */ }",
            expect![[r#"
                BloomProgram {
                    structs: [],
                    enums: [],
                    functions: [
                        BloomFn {
                            name: "greet",
                            params: [
                                BloomParam {
                                    name: "name",
                                    ty: "&str",
                                },
                            ],
                            return_type: Some(
                                "String",
                            ),
                            body: "{ /* say hello to the person */ }",
                        },
                    ],
                    impl_blocks: [],
                }
            "#]],
        );
    }

    #[test]
    fn parse_function_no_return_type() {
        check(
            "fn main() { /* do the thing */ }",
            expect![[r#"
                BloomProgram {
                    structs: [],
                    enums: [],
                    functions: [
                        BloomFn {
                            name: "main",
                            params: [],
                            return_type: None,
                            body: "{ /* do the thing */ }",
                        },
                    ],
                    impl_blocks: [],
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
                BloomProgram {
                    structs: [],
                    enums: [],
                    functions: [],
                    impl_blocks: [
                        BloomImpl {
                            type_name: "Card",
                            methods: [
                                BloomFn {
                                    name: "judge",
                                    params: [
                                        BloomParam {
                                            name: "self",
                                            ty: "Self",
                                        },
                                        BloomParam {
                                            name: "response",
                                            ty: "&str",
                                        },
                                    ],
                                    return_type: Some(
                                        "bool",
                                    ),
                                    body: "{\n                    /* check if response matches */\n                }",
                                },
                            ],
                        },
                    ],
                }
            "#]],
        );
    }

    #[test]
    fn parse_multiline_comment_body() {
        check(
            r#"
            fn do_stuff() {
                /* this is a longer description
                   that spans multiple lines
                   and has plenty of detail */
            }
            "#,
            expect![[r#"
                BloomProgram {
                    structs: [],
                    enums: [],
                    functions: [
                        BloomFn {
                            name: "do_stuff",
                            params: [],
                            return_type: None,
                            body: "{\n                /* this is a longer description\n                   that spans multiple lines\n                   and has plenty of detail */\n            }",
                        },
                    ],
                    impl_blocks: [],
                }
            "#]],
        );
    }

    #[test]
    fn parse_generic_types() {
        check(
            "fn process(items: Vec<Card>) -> HashMap<String, Vec<u32>> { /* do it */ }",
            expect![[r#"
                BloomProgram {
                    structs: [],
                    enums: [],
                    functions: [
                        BloomFn {
                            name: "process",
                            params: [
                                BloomParam {
                                    name: "items",
                                    ty: "Vec<Card>",
                                },
                            ],
                            return_type: Some(
                                "HashMap<String, Vec<u32>>",
                            ),
                            body: "{ /* do it */ }",
                        },
                    ],
                    impl_blocks: [],
                }
            "#]],
        );
    }

    #[test]
    fn parse_full_program() {
        let src = std::fs::read_to_string("examples/flashcards.bloom").unwrap();
        let p = parse_bloom(&src).unwrap();
        expect_file!["../tests/expect/flashcards.txt"].assert_debug_eq(&p);
    }
}
