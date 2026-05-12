use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::str::FromStr;

/// A unique identifier for an item in a BloomMap, assigned at registration time.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ItemId(u64);

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Base-36 encoding for compact LLM-friendly IDs
        write!(f, "{}", radix_fmt(self.0))
    }
}

impl FromStr for ItemId {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let n = u64::from_str_radix(s, 36)?;
        Ok(ItemId(n))
    }
}

/// Format a u64 as a base-36 string (0-9, a-z).
fn radix_fmt(mut n: u64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % 36) as usize]);
        n /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).unwrap()
}

/// A registered item in the BloomMap — an Item with an assigned ID and source access.
#[derive(Debug)]
pub struct RegisteredItem {
    pub id: ItemId,
    pub kind: ItemKind,
    pub span: Range<usize>,
    pub children: Vec<RegisteredItem>,
    /// Index into BloomMap::sources for retrieving source text.
    source_idx: usize,
}

/// A map of a Bloom program — tracks where items are declared across files
/// so the interpreter/MCP server can look them up and show source text to the LLM.
#[derive(Debug)]
pub struct BloomMap {
    counter: u64,
    items: Vec<RegisteredItem>,
    sources: Vec<SourceFile>,
    /// Flat index for O(1) lookup by ID.
    index: HashMap<ItemId, ItemLocation>,
}

/// A source file registered with the map.
#[derive(Debug)]
struct SourceFile {
    #[allow(dead_code)]
    path: String,
    source: String,
}

/// Location of an item within the BloomMap's item tree.
#[derive(Debug, Clone)]
struct ItemLocation {
    /// Index into BloomMap::items for top-level items.
    top_idx: usize,
    /// If Some, index into the top-level item's children.
    child_idx: Option<usize>,
}

/// A parsed item — the raw output from the parser, before ID assignment.
#[derive(Debug)]
pub struct Item {
    pub kind: ItemKind,
    pub span: Range<usize>,
    pub children: Vec<Item>,
}

#[derive(Debug)]
pub enum ItemKind {
    Struct {
        name: String,
    },
    Enum {
        name: String,
    },
    Fn {
        name: String,
    },
    Trait {
        name: String,
    },
    Impl {
        trait_name: Option<Type>,
        self_type: Type,
    },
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

impl fmt::Display for TypePattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypePattern::Name(name, args) => {
                write!(f, "{name}")?;
                if !args.is_empty() {
                    write!(f, "<")?;
                    for (i, arg) in args.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{arg}")?;
                    }
                    write!(f, ">")?;
                }
                Ok(())
            }
            TypePattern::Tuple(elems) => {
                write!(f, "(")?;
                for (i, elem) in elems.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{elem}")?;
                }
                write!(f, ")")
            }
            TypePattern::Other(s) => write!(f, "{s}"),
        }
    }
}

impl BloomMap {
    pub fn new() -> Self {
        BloomMap {
            counter: 0,
            items: Vec::new(),
            sources: Vec::new(),
            index: HashMap::new(),
        }
    }

    /// Register items from a parsed file into the map, assigning IDs.
    pub fn add_file(&mut self, path: &str, source: &str, items: Vec<Item>) {
        let source_idx = self.sources.len();
        self.sources.push(SourceFile {
            path: path.to_string(),
            source: source.to_string(),
        });

        for item in items {
            let registered = self.register_item(item, source_idx);
            let top_idx = self.items.len();

            // Index the top-level item
            self.index.insert(
                registered.id,
                ItemLocation {
                    top_idx,
                    child_idx: None,
                },
            );

            // Index children
            for (child_idx, child) in registered.children.iter().enumerate() {
                self.index.insert(
                    child.id,
                    ItemLocation {
                        top_idx,
                        child_idx: Some(child_idx),
                    },
                );
            }

            self.items.push(registered);
        }
    }

    fn next_id(&mut self) -> ItemId {
        self.counter += 1;
        ItemId(self.counter)
    }

    fn register_item(&mut self, item: Item, source_idx: usize) -> RegisteredItem {
        let id = self.next_id();
        let children = item
            .children
            .into_iter()
            .map(|child| self.register_item(child, source_idx))
            .collect();
        RegisteredItem {
            id,
            kind: item.kind,
            span: item.span,
            children,
            source_idx,
        }
    }

    /// Look up the source text of an item by name.
    pub fn lookup(&self, name: &str) -> Option<&str> {
        self.find_by_name(name).map(|item| self.source_text(item))
    }

    /// Find a registered item by ID.
    pub fn get(&self, id: ItemId) -> Option<&RegisteredItem> {
        let loc = self.index.get(&id)?;
        let top = &self.items[loc.top_idx];
        match loc.child_idx {
            None => Some(top),
            Some(child_idx) => Some(&top.children[child_idx]),
        }
    }

    /// Find an item by name (searches top-level items and children).
    pub fn find_by_name(&self, name: &str) -> Option<&RegisteredItem> {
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

    /// Get the source text for a registered item.
    pub fn source_text(&self, item: &RegisteredItem) -> &str {
        let source = &self.sources[item.source_idx].source;
        &source[item.span.clone()]
    }

    /// Iterate over all top-level registered items.
    pub fn items(&self) -> &[RegisteredItem] {
        &self.items
    }
}

impl ItemKind {
    /// Get the name of this item kind, if it has one.
    pub fn name(&self) -> Option<&str> {
        match self {
            ItemKind::Struct { name } => Some(name),
            ItemKind::Enum { name } => Some(name),
            ItemKind::Fn { name } => Some(name),
            ItemKind::Trait { name } => Some(name),
            ItemKind::Impl { .. } => None,
        }
    }
}

impl RegisteredItem {
    pub fn name(&self) -> Option<&str> {
        self.kind.name()
    }
}

impl Item {
    pub fn name(&self) -> Option<&str> {
        self.kind.name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_id_roundtrip() {
        for n in [0, 1, 35, 36, 100, 1000, u64::MAX] {
            let id = ItemId(n);
            let s = id.to_string();
            let parsed: ItemId = s.parse().unwrap();
            assert_eq!(id, parsed, "roundtrip failed for {n}: displayed as '{s}'");
        }
    }

    #[test]
    fn item_id_display_compact() {
        assert_eq!(ItemId(1).to_string(), "1");
        assert_eq!(ItemId(35).to_string(), "z");
        assert_eq!(ItemId(36).to_string(), "10");
    }
}
