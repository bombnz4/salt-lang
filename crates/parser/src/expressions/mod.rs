use span::Span;

use crate::expressions::{identifier::Identifier, number::NumberLiteral, string::StringLiteral, tuple::Tuple, unit::Unit, wildcard::Wildcard};

pub mod string;
pub mod number;
pub mod tuple;
pub mod identifier;
pub mod unit;
pub mod wildcard;

#[derive(Debug)]
pub enum ExpressionKind {
    /// The unit literal is a null-value representing nothing.
    /// ```
    /// pub fn thisReturnsNothing() -> () {
    ///     print("I am returning nothing!")
    /// }
    /// ```
    Unit(Unit),

    /// A wildcard expression representing a discarded value.
    Wildcard(Wildcard),

    /// A string literal.
    StringLiteral(StringLiteral),

    /// A number literal.
    NumberLiteral(NumberLiteral),

    /// A tuple literal containing other expressions, ordered.
    Tuple(Tuple),

    /// An identifier.
    Identifier(Identifier),
}

#[derive(Debug)]
pub struct Expression {
    pub span: Span,
    pub expr_kind: ExpressionKind,
}

impl Expression {
    pub fn new(span: Span, expr_kind: ExpressionKind) -> Self {
        Self {
            span,
            expr_kind,
        }
    }
}