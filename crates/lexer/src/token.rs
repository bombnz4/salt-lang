use span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Unknown,

    Number(String),
    String(String),

    Identifier(String),
    Keyword(String),

    Op(String),
    Symbol(String),
    Delim(String),
}

#[derive(Debug, Clone, PartialEq)]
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

            TokenKind::Unknown => f.write_str("unknown"),
        }
    }
}