use lexer::token::Token;

use crate::types::Type;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct UnsafeType {
    /// The asterisk token (`*`).
    pub asterisk_token: Token,

    /// The type to declare as unsafe.
    pub ty: Box<Type>,
}