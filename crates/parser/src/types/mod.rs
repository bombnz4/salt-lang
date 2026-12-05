use span::Span;

use crate::types::simpleton::Simpleton;

pub mod simpleton;

#[derive(Debug)]
pub enum TypeKind {
    /// Simpleton type:
    /// 
    /// The simpleton type represents one named identifier as a type,
    /// which is then evaluated in the types engine later on. It refers
    /// to an already defined type in the scope, although if it's not defined,
    /// an error will be raised during compilation.
    Simpleton(Simpleton),
}

#[derive(Debug)]
pub struct Type {
    /// The type kind.
    /// 
    /// Different type kinds can be explored in the enum `TypeKind`,
    /// which cannot stand alone but have to be paired with this struct.
    pub kind: TypeKind,

    /// The location for the type expression.
    pub span: Span
}

impl Type {
    pub fn new(kind: TypeKind, span: Span) -> Self {
        Self {
            kind,
            span,
        }
    }
}