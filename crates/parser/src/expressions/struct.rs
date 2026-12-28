use lexer::token::Token;

use crate::expressions::Expression;

pub enum StructEntry {
    /// A tagged struct entry,
    /// ```
    /// Foo {
    ///     bar: baz
    /// }
    /// ```
    Tagged {
        /// The name of the tagged struct entry.
        name: Token,

        /// The attributed value to the tag.
        expr: Expression,
    },

    /// Untagged:
    /// ```
    /// Foo {
    ///     bar, // Untagged
    /// }
    /// ```
    Untagged(Token),
}

pub struct StructLiteral {
    /// The expression which carries the struct.
    pub struct_expr: Expression,

    /// The opening brace token.
    pub opening_brace_token: Token,

    /// The struct entries.
    /// ```
    /// let part = Part {
    ///     name, // Untagged
    ///     color: Color::fromRGB(255, 255, 255), // Tagged
    /// }
    /// ```
    pub entries: Vec<StructEntry>,

    /// The closing brace token.
    pub closing_brace_token: Token,
}