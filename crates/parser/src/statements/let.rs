use lexer::token::Token;

use crate::{expressions::Expression, patterns::Pattern};

#[derive(Debug)]
pub struct Let {
    /// The `let` token starting the statement.
    /// ```
    /// let counter = 0;
    /// ```
    /// `let` is the starting token.
    pub let_token: Token,

    /// The assigned pattern.
    /// ```
    /// let mut counter = 0; // -> counter is the pattern.
    /// let Ok(v) = self.perform() else { error() }; // Ok(v) is the pattern.
    /// let (succ, res) = pcall(fn() -> string { "success" }); // (succ, res is the pattern).
    /// ```
    pub assign: Pattern,

    /// The `mut` token (if present) allowing mutability.
    /// ```
    /// let (succ, res) = pcall(fn() -> string { "success" }); // No mutability token!
    /// let mut counter = 0; // Mutability token present
    /// ```
    pub mut_token: Option<Token>,

    /// The `=` token (if present). This token is not present if no value is initiated.
    /// ```
    /// let counter; // No `=` token!
    /// let value = perform_action(); // `=` token is here
    /// ```
    pub eq_token: Option<Token>,

    /// The attributed expression, or the right side of the statement. If a `=` token is parsed,
    /// then an expression is required.
    /// ```
    /// let counter; // No attributed expression
    /// let value = perform_action(); // `perform_action()` is the attributed
    /// //                               expression.
    /// ```
    pub expr: Option<Expression>,
}