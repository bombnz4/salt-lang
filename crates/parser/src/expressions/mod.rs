use span::Span;

use crate::expressions::{call::Call, identifier::Identifier, number::NumberLiteral, slice::Slice, string::StringLiteral, tuple::Tuple, unit::Unit, wildcard::Wildcard};

pub mod string;
pub mod number;
pub mod tuple;
pub mod identifier;
pub mod unit;
pub mod wildcard;
pub mod slice;
pub mod call;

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

    /// A slice literal containing elements within the delimiters `[]`.
    Slice(Slice),

    /// A function invocation
    /// ```
    /// foo(1, 2, 3)
    /// ```
    Call(Call),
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