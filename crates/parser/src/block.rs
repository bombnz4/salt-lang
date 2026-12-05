use lexer::token::Token;

use crate::statements::Statement;

#[derive(Debug)]
pub struct Block {
    /// The opening brace token.
    /// ```
    /// { // This
    /// }
    /// ```
    pub opening_brace: Token,

    /// The statements contained within the delimiters.
    /// ```
    /// {
    ///     let foo = bar;
    /// }
    /// ```
    /// `let foo = bar` is the statement.
    pub statements: Vec<Statement>,

    /// The closing brace token.
    /// ```
    /// {
    /// } // This
    /// ```
    pub closing_brace: Token,
}