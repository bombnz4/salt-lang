use span::Span;

use crate::{
    types::{
        function_type::FunctionType, simpleton::Simpleton, slice::SliceType, r#struct::StructType,
        tuple::TupleType, unsafe_type::UnsafeType,
    },
    visibility_modifier::VisibilityModifier,
};

pub mod function_type;
pub mod simpleton;
pub mod slice;
pub mod r#struct;
pub mod tuple;
pub mod unsafe_type;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum TypeKind {
    /// Simpleton type:
    ///
    /// The simpleton type represents one named identifier as a type,
    /// which is then evaluated in the types engine later on. It refers
    /// to an already defined type in the scope, although if it's not defined,
    /// an error will be raised during compilation.
    Simpleton(Simpleton),

    /// Function type:
    ///
    /// The function type represents a callable function (syntax `foo(bar)`) that is annotated
    /// with the argument list and the return type.
    Function(FunctionType),

    /// Slice type:
    ///
    /// The slice type represents an array filled with *one* type.
    Slice(SliceType),

    /// Tuple type:
    ///
    /// The tuple type can be represented with `()` and contains elements at a fixed position.
    Tuple(TupleType),

    /// Unsafe type:
    ///
    /// This type refers to an unsafe type of `T` where `T` could also be nil. It is only usable and
    /// declarable in an `unsafe` context, such as an unsafe function or an unsafe block. The syntax for
    /// annotating this type is `*T` where `T` is the type you want to unstabilise.
    Unsafe(UnsafeType),

    /// Struct type:
    ///
    /// This type refers to a struct instance, or when defining a struct. The struct definition defines the type, and
    /// struct creations inherit that type.
    /// ```
    /// // The type gets declared
    /// struct Foo {
    ///     bar: String,
    /// }
    ///
    /// // ... somewhere later in the code
    ///
    /// // `foo` inherits type `Foo`
    /// let foo = Foo {
    ///     bar: String,
    /// };
    /// ```
    Struct(StructType),

    /// Compiler infer:
    ///
    /// This type is only produced by the compiler itself,
    /// so it cannot carry any location data. It is used as a placeholder where
    /// the compiler itself should infer what the type is. This appears in statements,
    /// where no type is attributed like:
    /// ```
    /// let foo = bar() // No specified type
    /// ```
    CompilerInfer,

    /// The number type:
    ///
    /// This is a number literal and has the internal compiler type 'number'.
    Number,

    /// Unit type:
    ///
    /// This type is equivelant to `nil` but it will always stay `nil`.
    Unit,

    /// String type:
    ///
    /// This is a string literal and has the internal compiler type 'string'.
    String,

    /// Unknown:
    ///
    /// The compiler was unable to determine the type.
    Unknown,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct Type {
    /// The type kind.
    ///
    /// Different type kinds can be explored in the enum `TypeKind`,
    /// which cannot stand alone but have to be paired with this struct.
    pub kind: TypeKind,

    /// The location for the type expression.
    pub span: Span,
}

impl Type {
    pub fn new(kind: TypeKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn to_simple_str(&self) -> String {
        match self.kind {
            TypeKind::Simpleton(ref simpleton) => simpleton.name.as_literal().to_string(),
            TypeKind::CompilerInfer => "unknown".to_string(),
            TypeKind::Unit => "()".to_string(),
            TypeKind::Number => "number".to_string(),
            TypeKind::String => "string".to_string(),
            TypeKind::Unknown => "unknown".to_string(),
            TypeKind::Function(ref function) => format!(
                "({}) -> {}",
                function
                    .arguments
                    .iter()
                    .map(|e| e.to_simple_str())
                    .collect::<Vec<_>>()
                    .concat()
                    .as_str(),
                function.return_type.to_simple_str().as_str(),
            ),
            TypeKind::Slice(ref slice) => format!("[{}]", slice.element_type.to_simple_str()),
            TypeKind::Tuple(..) => "tuple".to_string(),
            TypeKind::Unsafe(ref unsafe_ty) => format!("*{}", unsafe_ty.ty.to_simple_str()),
            TypeKind::Struct(ref struct_ty) => format!(
                "{}{} {{\n{}\n}}",
                if let VisibilityModifier::Public(ref kword) =
                    struct_ty.struct_stmt.visibility_modifier
                {
                    kword.as_literal().to_string() + " "
                } else {
                    String::new()
                },
                struct_ty.struct_stmt.struct_name.as_literal().to_string(),
                struct_ty.struct_stmt.entries.iter().map(|e| format!("{}{}: {}", if let VisibilityModifier::Public(ref kword) = e.visibility_modifier {
                    kword.as_literal().to_string() + " "
                } else {
                    String::new()
                }, e.entry_name.as_literal().to_string(), e.entry_type.to_simple_str())).collect::<Vec<_>>().concat()
            ),
        }
    }
}
