use lexer::token::Token;

#[derive(Debug)]
pub struct NumberLiteral {
    /// The number (format retained), how it was originally written.
    /// ```
    /// 1e15
    /// 0x400
    /// ```
    /// will be retained as-is.
    pub number: Token,
}