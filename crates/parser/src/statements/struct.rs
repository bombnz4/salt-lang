use lexer::token::Token;

use crate::{types::Type, visibility_modifier::VisibilityModifier};

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct StructEntry {
    /// The visibility modifier.
    pub visibility_modifier: VisibilityModifier,

    /// The entry name.
    pub entry_name: Token,

    /// The colon (`:`) token.
    pub colon_token: Token,

    /// The type assigned to the entry.
    pub entry_type: Type,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct Struct {
    /// The visibility modifier attached to this struct.
    pub visibility_modifier: VisibilityModifier,

    /// The `struct` keyword token.
    pub struct_keyword: Token,

    /// The struct name.
    pub struct_name: Token,

    /// The opening brace token (optional).
    pub opening_brace_token: Option<Token>,

    /// The struct entries.
    pub entries: Vec<StructEntry>,

    /// The closing brace token (optional).
    pub closing_brace_token: Option<Token>,
}