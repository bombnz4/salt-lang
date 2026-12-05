use span::Span;

#[derive(Debug)]
pub enum LexerErrorType {
    UnterminatedString,
    UnterminatedEscapeSequence,
    UnknownEscapeSequence(char),
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct LexerError {
    span: Span,

    error: LexerErrorType,
}

impl LexerError {
    pub fn new(span: Span, error: LexerErrorType) -> Self {
        Self {
            span,
            error,
        }
    }
}