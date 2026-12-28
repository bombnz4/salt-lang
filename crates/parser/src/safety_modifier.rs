use lexer::token::Token;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum SafetyModifier {
    Default,
    Unsafe(Token),
}