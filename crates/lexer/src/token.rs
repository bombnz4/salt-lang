use span::Span;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum TokenKind {
    EOF,
    Unknown,

    Number(String),
    String(String),

    Identifier(String),
    Keyword(String),

    Op(String),
    Symbol(String),
    Delim(String),

    Wildcard,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct Token {
    pub span: Span,
    pub kind: TokenKind,
}

impl Token {
    pub fn new(span: Span, kind: TokenKind) -> Self {
        Self { span, kind }
    }

    pub fn without_location(kind: TokenKind) -> Self {
        Self {
            span: Span::new(0, 0),
            kind,
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            TokenKind::Keyword(ref kword) => if kword != "" { f.write_str(&format!("keyword `{}`", kword)) } else { f.write_str("keyword") },
            TokenKind::Delim(ref delim) => f.write_str(&format!("`{}`", delim)),
            TokenKind::Identifier(ref ident) => f.write_str(&format!("identifier `{}`", ident)),
            TokenKind::Number(ref num) => f.write_str(&format!("{}", num)),
            TokenKind::Op(ref op) => f.write_str(&format!("`{}`", op)),
            TokenKind::String(ref str) => f.write_str(&format!("\"{}\"", str)),
            TokenKind::Symbol(ref symbol) => f.write_str(&format!("`{}`", symbol)),

            TokenKind::Wildcard => f.write_str("_"),
            TokenKind::Unknown => f.write_str("unknown"),
            TokenKind::EOF => f.write_str("eof"),
        }
    }
}

impl Token {
    pub fn as_literal(&self) -> &str {
        match self.kind {
            TokenKind::Delim(ref delim) => delim.as_str(),
            TokenKind::Identifier(ref ident) => ident.as_str(),
            TokenKind::Keyword(ref keyword) => keyword.as_str(),
            TokenKind::Number(ref number) => number.as_str(),
            TokenKind::Op(ref op) => op.as_str(),
            TokenKind::String(ref str) => str.as_str(),
            TokenKind::Symbol(ref symbol) => symbol.as_str(),
            TokenKind::Wildcard => "_",
            TokenKind::Unknown => "unknown",
            TokenKind::EOF => "eof",
        }
    }
}