use lexer::token::Token;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum VisibilityModifier {
    Default,
    Public(Token),
}