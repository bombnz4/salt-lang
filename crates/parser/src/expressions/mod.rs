use span::Span;

use crate::expressions::{
    call::Call, identifier::Identifier, number::NumberLiteral, path::Path, slice::Slice,
    string::StringLiteral, tuple::Tuple, unit::Unit, wildcard::Wildcard,
};

pub mod call;
pub mod identifier;
pub mod number;
pub mod path;
pub mod slice;
pub mod string;
pub mod r#struct;
pub mod tuple;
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

    /// A slice literal containing elements within the delimiters `[]`.
    Slice(Slice),

    /// A function invocation
    /// ```
    /// foo(1, 2, 3)
    /// ```
    Call(Call),

    /// A path literal.
    Path(Path),
}

#[derive(Debug)]
pub struct Expression {
    pub span: Span,
    pub kind: ExpressionKind,
}

impl ExpressionKind {
    pub fn to_string(&self) -> String {
        let str: String = match self {
            Self::Unit(_) => String::from("()"),
            Self::Call(call) => format!(
                "{}({})",
                call.caller.kind.to_string(),
                call.arguments
                    .iter()
                    .map(|e| e.kind.to_string())
                    .collect::<Vec<_>>()
                    .concat(),
            ),
            Self::Identifier(ident) => ident.ident_token.as_literal().to_string(),
            Self::NumberLiteral(number) => number.number.as_literal().to_string(),
            Self::Path(path) => path.path_indices.iter().map(|indice| {
                let str = format!(
                    "{}{}{}{}{}",
                    if let Some(ref tok) = indice.colon_token {
                        tok.as_literal()
                    } else {
                        ""
                    },
                    indice.segment_name.as_literal(),
                    if indice.opening_angular_bracket_token.is_some() {
                        "<"
                    } else {
                        ""
                    },
                    indice.type_arguments.iter().map(|e| e.to_simple_str()).collect::<Vec<_>>().concat(),
                    if indice.closing_angular_bracket_token.is_some() {
                        ">"
                    } else {
                        ""
                    }
                );

                str
            }).collect::<Vec<_>>().concat(),
            Self::Slice(slice) => format!("[{}]", slice.elements.iter().map(|e| e.kind.to_string()).collect::<Vec<_>>().concat()),
            Self::StringLiteral(str) => str.string.as_literal().to_string(),
            Self::Tuple(tuple) => format!("({})", tuple.elements.iter().map(|e| e.kind.to_string()).collect::<Vec<_>>().concat()),
            Self::Wildcard(_) => String::from("_"),
        };

        str
    }
}

impl Expression {
    pub fn new(span: Span, kind: ExpressionKind) -> Self {
        Self { span, kind }
    }
}
