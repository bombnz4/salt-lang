use parser::{safety_modifier::SafetyModifier, visibility_modifier::VisibilityModifier};

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum TypeOwner {
    /// Local: The type is assigned to a local variable.
    /// ```
    /// let foo = bar(); // `foo` is assigned `typeof(bar())`
    /// ```
    /// The first argument is the variable name, the second argument is the
    /// variable ID.
    Local(String, usize),

    /// LocalFunction: The type is assigned to a function declared in the same file, regardless
    /// of visibility or safety.
    LocalFunction {
        name: String,
        index: usize,
        visibility: VisibilityModifier,
        safety: SafetyModifier,
    },

    Struct {
        name: String,
        index: usize,
        visibility: VisibilityModifier,
    },
}