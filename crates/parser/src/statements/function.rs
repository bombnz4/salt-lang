
use crate::{
    block::Block, function_header::FunctionHeader,
};

#[derive(Debug)]
pub struct Function {
    /// The function header parsed. The function header looks like this:
    /// ```
    /// pub fn collectRecursive(list: Vec<String>, out: Vec<Number>) -> ()
    /// ```
    /// Alternatives: "function signature"
    pub function_header: FunctionHeader,

    /// The parsed block body.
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
    /// is the parsed block body.
    pub block: Block,
}
