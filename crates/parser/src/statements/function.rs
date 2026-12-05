use lexer::token::Token;

use crate::{
    function_header::FunctionHeader, statements::Statement,
};

#[derive(Debug)]
pub struct Function {
    /// The function header parsed. The function header looks like this:
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>) -> ()
    /// ```
    /// Alternatives: "function signature"
    pub function_header: FunctionHeader,

    /// The statement body parsed.
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>) -> () {
    ///     list.iter().map(|str: String| str.len()).collect()
    /// }
    /// ```
    /// Below:
    ///
    /// ```
    /// {
    ///     list.iter().map(|str: String| str.len()).collect()
    /// }
    /// ```
    /// is the statement body.
    pub body: Vec<Statement>,
}
