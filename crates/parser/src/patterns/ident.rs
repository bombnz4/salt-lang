use lexer::token::Token;

use crate::types::Type;

#[derive(Debug)]
pub struct IdentPat {
    /// The identifier token in the pattern.
    pub ident_token: Token,

    /// The optional `:` token, if a type is present.
    pub colon_token: Option<Token>,

    /// The optional type value, if a type is present.
    pub ident_type: Option<Type>,
}