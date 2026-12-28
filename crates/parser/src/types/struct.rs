use crate::statements::r#struct::Struct;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct StructType {
    /// The struct statement.
    pub struct_stmt: Struct,
}