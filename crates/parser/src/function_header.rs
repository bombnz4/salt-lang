use lexer::token::Token;

use crate::{types::Type, visibility_modifier::VisibilityModifier};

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