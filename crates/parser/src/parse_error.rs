use std::fmt::Debug;

use span::Span;

pub enum ParserErrorType {
    UnexpectedEOF,
    UnknownDelimiter(String),
    ExpectedToken(String, String),
    UnexpectedToken(String),
    ErrorWhile(String),
    ExpectedValidAssignValue(String),
    UnknownLocal(String),
    UnknownType(String),
    ExpectedType(String, String),
    NonCallableType(String),
    UntypedFnParameter(String),
    MismatchedArguments(String, String, String),
    UnsafeTypeInWrongContext(String),
}

impl Debug for ParserErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Self::UnexpectedEOF => "Unexpected EOF",
            Self::ExpectedToken(t1, t2) => &format!("Expected {}, got {} instead", t1, t2),
            Self::UnexpectedToken(t) => &format!("Unexpected token {}", &t),
            Self::UnknownDelimiter(delim) => &format!("Unknown delimiter {}", delim),
            Self::ErrorWhile(err) => &format!("Error while {}", err),
            Self::ExpectedValidAssignValue(got) => {
                &format!("Expected valid assign value, got {}", got)
            }
            Self::UnknownLocal(local) => &format!("Unknown local {}", local),
            Self::UnknownType(ty) => &format!("Unknown type {}", ty),
            Self::ExpectedType(expected, got) => {
                &format!("Expected type {}, got type {}", expected, got)
            }
            Self::NonCallableType(ty) => &format!("Cannot call value of type {}", ty),
            Self::UntypedFnParameter(param) => &format!("Parameter {} was not assigned a type", param),
            Self::MismatchedArguments(caller, expected, got) => &format!(
                "Argument list mismatch when calling {}; expected {}, got {}",
                caller,
                expected,
                got,
            ),
            Self::UnsafeTypeInWrongContext(ty) => &format!("Unsafe type {} has to be declared in an unsafe context", ty),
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
            Self::ExpectedValidAssignValue(_) => 6,
            Self::UnknownLocal(_) => 7,
            Self::ExpectedType(_, _) => 8,
            Self::NonCallableType(_) => 9,
            Self::UntypedFnParameter(_) => 10,
            Self::MismatchedArguments(_, _, _) => 11,
            Self::UnknownType(_) => 12,
            Self::UnsafeTypeInWrongContext(_) => 13,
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
        Self { span, error }
    }
}
