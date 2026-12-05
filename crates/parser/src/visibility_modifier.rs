use lexer::token::Token;

#[derive(Debug)]
pub enum VisibilityModifier {
    Default,
    Public(Token),
}