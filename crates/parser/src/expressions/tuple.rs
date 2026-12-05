use lexer::token::Token;

use crate::expressions::Expression;

#[derive(Debug)]
pub struct Tuple {
    /// The opening parenthesis token.
    pub opening_paren: Token,

    /// All elements of the tuple, ordered.
    /// ```
    /// (a, foo, 123, bar, "hi!")
    /// ```
    /// Each element will be ordered according to their placement
    /// in the tuple.
    pub elements: Vec<Expression>,

    /// The closing parenthesis token.
    pub closing_paren: Token,
}