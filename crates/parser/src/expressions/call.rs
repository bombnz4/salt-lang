use lexer::token::Token;

use crate::expressions::Expression;

#[derive(Debug)]
pub struct Call {
    /// The function being invoked.
    /// ```
    /// a()
    /// ```
    /// `a` is the function being invoked.
    pub caller: Box<Expression>,

    /// The opening parenthesis token.
    pub opening_paren: Token,

    /// Every argument that is passed into this function, ordered.
    /// ```
    /// foo(1, 2, 3)
    /// ```
    /// `1, 2, 3` are the arguments.
    pub arguments: Vec<Expression>,

    /// The closing parenthesis token.
    pub closing_paren: Token,
}