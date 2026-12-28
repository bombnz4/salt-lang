use crate::types::Type;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct FunctionType {
    /// The ordered arguments that should be passed in.
    pub arguments: Vec<Type>,

    /// The return type (must be annotated).
    pub return_type: Box<Type>,
}