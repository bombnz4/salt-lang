use lexer::token::Token;

use crate::types::Type;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct SliceType {
    /// The opening bracket token.
    pub opening_bracket_token: Token,

    /// The element type.
    pub element_type: Box<Type>,

    /// The closing bracket token.
    pub closing_bracket_token: Token,
}