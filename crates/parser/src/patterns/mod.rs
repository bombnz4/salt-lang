use span::Span;

use crate::patterns::{ident::IdentPat, tuple::TuplePat};

pub mod ident;
pub mod tuple;

#[derive(Debug)]
pub enum PatternKind {
    /// An identifier pattern.
    Ident(IdentPat),

    /// A tuple pattern similarly constructed to the Tuple expression.
    Tuple(TuplePat),
}

#[derive(Debug)]
pub struct Pattern {
    /// The pattern kind.
    pub kind: PatternKind,

    /// The span.
    pub span: Span,
}

impl ToString for PatternKind {
    fn to_string(&self) -> String {
        match self {
            PatternKind::Ident(ident) => format!(
                "{}{}{}",
                ident.ident_token.as_literal(),
                if let Some(ref tok) = ident.colon_token {
                    tok.as_literal()
                } else {
                    ""
                },
                if let Some(ref ty) = ident.ident_type {
                    ty.to_simple_str()
                } else {
                    "".to_string()
                }
            ),

            PatternKind::Tuple(tuple) => format!(
                "({})",
                tuple
                    .elements
                    .iter()
                    .map(|e| e.kind.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

impl Pattern {
    pub fn new(span: Span, kind: PatternKind) -> Self {
        Self { kind, span }
    }
}
