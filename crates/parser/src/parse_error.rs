use span::Span;

#[derive(Debug)]
pub enum ParserErrorType {
    UnexpectedEOF,
    UnknownDelimiter(String),
    ExpectedToken(String, String),
    UnexpectedToken(String),
}

#[derive(Debug)]
pub struct ParserError {
    span: Span,

    error: ParserErrorType,
}

impl ParserError {
    pub fn new(span: Span, error: ParserErrorType) -> Self {
        Self {
            span,
            error,
        }
    }
}