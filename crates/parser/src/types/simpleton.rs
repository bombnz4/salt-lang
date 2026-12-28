use lexer::token::Token;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct Simpleton {
    /// The identifier.
    pub name: Token,
}