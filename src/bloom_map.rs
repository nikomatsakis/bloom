use std::ops::Range;

/// A map of a Bloom source file — tracks where items are declared
/// so the interpreter/MCP server can look them up and show source text to the LLM.
#[derive(Debug)]
pub struct BloomMap {
    pub source: String,
    pub items: Vec<Item>,
}

/// A top-level item (or a child item within an impl/trait block).
#[derive(Debug)]
pub struct Item {
    pub kind: ItemKind,
    pub span: Range<usize>,
    pub children: Vec<Item>,
}

#[derive(Debug)]
pub enum ItemKind {
    Struct { name: String },
    Enum { name: String },
    Fn { name: String },
    Trait { name: String },
    Impl { trait_name: Option<Type>, self_type: Type },
}

/// A simplified type representation. Carries both a pattern for matching
/// and a span for retrieving the full source text.
#[derive(Debug)]
pub struct Type {
    pub pattern: TypePattern,
    pub span: Range<usize>,
}

/// Simplified type pattern for querying. Strips references, Box, Arc, Rc
/// down to the inner type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypePattern {
    /// A named type with optional generic arguments.
    /// `Card` = Name("Card", [])
    /// `Vec<Card>` = Name("Vec", [Name("Card", [])])
    /// `HashMap<String, Card>` = Name("HashMap", [Name("String", []), Name("Card", [])])
    Name(String, Vec<TypePattern>),

    /// A tuple type: `(String, u32)` = Tuple([Name("String", []), Name("u32", [])])
    Tuple(Vec<TypePattern>),

    /// Catch-all for types we don't simplify further.
    Other(String),
}

impl BloomMap {
    /// Look up the source text of an item by name.
    pub fn lookup(&self, name: &str) -> Option<&str> {
        self.find_item(name).map(|item| &self.source[item.span.clone()])
    }

    /// Find an item by name (searches top-level items and impl children).
    pub fn find_item(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name() == Some(name) {
                return Some(item);
            }
            for child in &item.children {
                if child.name() == Some(name) {
                    return Some(child);
                }
            }
        }
        None
    }

    /// Get the source text for an item.
    pub fn source_text(&self, item: &Item) -> &str {
        &self.source[item.span.clone()]
    }
}

impl Item {
    /// Get the name of this item, if it has one.
    pub fn name(&self) -> Option<&str> {
        match &self.kind {
            ItemKind::Struct { name } => Some(name),
            ItemKind::Enum { name } => Some(name),
            ItemKind::Fn { name } => Some(name),
            ItemKind::Trait { name } => Some(name),
            ItemKind::Impl { .. } => None,
        }
    }
}
