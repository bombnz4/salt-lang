use std::fmt::Debug;

use span::Span;

pub enum ParserErrorType {
    UnexpectedEOF,
    UnknownDelimiter(String),
    ExpectedToken(String, String),
    UnexpectedToken(String),
    ErrorWhile(String),
}

impl Debug for ParserErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Self::UnexpectedEOF => "Unexpected EOF",
            Self::ExpectedToken(t1, t2) => &format!("Expected {}, got {} instead", t1, t2),
            Self::UnexpectedToken(t) => &format!("Unexpected token {}", &t),
            Self::UnknownDelimiter(delim) => &format!("Unknown delimiter {}", delim),
            Self::ErrorWhile(err) => &format!("Error while {}", err),
        };

        f.write_str(str)
    }
}

impl ParserErrorType {
    pub fn code(&self) -> usize {
        match self {
            Self::UnexpectedEOF => 1,
            Self::UnknownDelimiter(_) => 2,
            Self::ExpectedToken(_, _) => 3,
            Self::UnexpectedToken(_) => 4,
            Self::ErrorWhile(_) => 5,
        }
    }
}

#[derive(Debug)]
pub struct ParserError {
    pub span: Span,

    pub error: ParserErrorType,
}

pub type ParserErrorCollected = Vec<ParserError>;

impl ParserError {
    pub fn new(span: Span, error: ParserErrorType) -> Self {
        Self {
            span,
            error,
        }
    }
}