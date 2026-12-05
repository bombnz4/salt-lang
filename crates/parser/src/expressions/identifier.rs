use lexer::token::Token;

#[derive(Debug)]
pub struct Identifier {
    /// The identifier token.
    /// ```
    /// foo // Identifier
    /// ```
    pub ident_token: Token,
}