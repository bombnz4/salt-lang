use lexer::token::Token;

use crate::patterns::Pattern;

#[derive(Debug)]
pub struct TuplePat {
    /// The opening parenthesis token.
    pub opening_paren_token: Token,

    /// The values inside the tuple.
    pub elements: Vec<Pattern>,

    /// The closing parenthesis token.
    pub closing_paren_token: Token,
}