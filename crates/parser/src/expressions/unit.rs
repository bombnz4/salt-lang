use lexer::token::Token;

#[derive(Debug)]
pub struct Unit {
    /// The opening parenthesis token.
    pub opening_paren: Token,

    /// The closing parenthesis token.
    pub closing_paren: Token,
}