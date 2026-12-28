use lexer::token::Token;

use crate::types::Type;

#[derive(Debug)]
pub struct PathIndice {
    /// The `::` token (not present in the last path indice).
    pub colon_token: Option<Token>,

    /// The segment name.
    pub segment_name: Token,

    /// The `<` token (if type arguments are present).
    pub opening_angular_bracket_token: Option<Token>,

    /// Optional type arguments supplied.
    pub type_arguments: Vec<Type>,

    /// The `>` token (if type arguments are present).
    pub closing_angular_bracket_token: Option<Token>,
}

#[derive(Debug)]
pub struct Path {
    /// The indices of the path seperated by double colons.
    /// ```
    /// foo::bar::baz
    /// ```
    pub path_indices: Vec<PathIndice>,
}