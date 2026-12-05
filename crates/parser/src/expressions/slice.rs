use lexer::token::Token;

use crate::expressions::Expression;

#[derive(Debug)]
pub struct Slice {
    /// The opening bracket token.
    pub opening_bracket: Token,

    /// Every element in the slice, ordered.
    /// ```
    /// [a, b, "1", 2, 3]
    /// ```
    /// It's identical to Luau's native `{}` type, but only accepts arrays.
    pub elements: Vec<Expression>,

    /// The closing bracket.
    pub closing_bracket: Token,
}