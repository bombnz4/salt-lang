use lexer::token::Token;
use span::Span;

use crate::{safety_modifier::SafetyModifier, types::Type, visibility_modifier::VisibilityModifier};

#[derive(Debug)]
pub struct FnArg {
    /// The name given to the parameter.
    /// ```
    /// list: Vec<String>
    /// ```
    /// `list` is the parameter name.
    pub name: Token,

    /// The type attributed to the parameter.
    /// ```
    /// list: Vec<String>
    /// ```
    /// `Vec<String>` is the attributed type.
    pub ty: Option<Type>,
}

#[derive(Debug)]
pub struct FunctionHeader {
    /// The `fn` keyword the function (usually) starts with.
    /// ```
    /// fn collectRecursive()
    /// ```
    /// `fn` is the starting keyword.
    pub fn_keyword: Token,

    /// The optional visibility modifier which determines who can see the function.
    /// ```
    /// pub fn collectRecursive()
    /// ```
    /// `pub` means scripts that import this crate can see the function.
    pub visibility_modifier: VisibilityModifier,

    /// The optional safety modifier which determines if a function is potentially unstable.
    /// ```
    /// pub unsafe fn collectRecursive()
    /// ```
    /// `unsafe` means this function can potentially return unsafe values or perform unsafe instructions.
    pub safety_modifier: SafetyModifier,

    /// The function name.
    /// ```
    /// pub fn collectRecursive()
    /// ```
    /// `collectRecursive` is the function name.
    pub name: Token,

    /// The opening brace token starting the argument list.
    /// ```
    /// pub fn collectRecursive()
    /// ```
    /// `(` is the opening brace token.
    pub opening_brace: Token,

    /// A list of every parameter the function accepts in order.
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>)
    /// ```
    /// `list, out` are the defined parameters in order.
    pub parameters: Vec<FnArg>,

    /// The closing brace token ending the argument list.
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>)
    /// ```
    /// `)` is the closing brace token.
    pub closing_brace: Token,

    /// The return type specified by the function using the `->` token.
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>) -> ()
    /// ```
    /// `()` (unit type) is the specified return type. Non-specified return types default to the unit type (`()`).
    pub output_type: Option<Type>,
}

impl FunctionHeader {
    /// Returns the span of the function header.
    pub fn span(&self) -> Span {
        let start = if let VisibilityModifier::Public(ref token) = self.visibility_modifier {
            token.span.start()
        } else if let SafetyModifier::Unsafe(ref token) = self.safety_modifier {
            token.span.start()
        } else {
            self.fn_keyword.span.start()
        };

        let end = if let Some(ref ty) = self.output_type {
            ty.span.end()
        } else {
            self.closing_brace.span.end()
        };

        Span::new(start, end)
    }
}