use lexer::token::Token;

#[derive(Debug)]
pub struct Wildcard {
    /// The wildcard (`_`) token.
    pub wildcard_token: Token,
}