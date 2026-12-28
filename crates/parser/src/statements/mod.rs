use span::Span;

use crate::statements::{function::Function, r#let::Let, r#struct::Struct};

pub mod function;
pub mod r#let;
pub mod r#struct;

#[derive(Debug)]
pub enum StatementKind {
    Function(Function),
    Let(Let),
    Struct(Struct)
}

#[derive(Debug)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}

impl Statement {
    pub fn new(kind: StatementKind, span: Span) -> Self {
        Self {
            kind,
            span,
        }
    }

    /// Returns whether the statement can stand alone without
    /// needing to be nested inside another statement.
    /// ```
    /// pub fn i_can_stand() {
    ///     let i_cannot_stand = true;
    /// 
    ///     i_cannot_stand
    /// }
    /// ```
    pub fn can_stand(&self) -> bool {
        matches!(self.kind, StatementKind::Function(..))
    }
}