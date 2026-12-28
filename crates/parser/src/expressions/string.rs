use lexer::token::Token;

#[derive(Debug)]
pub struct StringLiteral {
    /// The string contained within the delimiters.
    /// ```
    /// "Hello world!"
    /// ```
    /// is a string literal.
    pub string: Token,
}