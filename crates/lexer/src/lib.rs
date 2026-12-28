use span::Span;

use crate::{
    lexer_error::{LexerError, LexerErrorType},
    token::{Token, TokenKind},
};

pub mod lexer_error;
pub mod token;

const KEYWORDS: &[&str] = &[
    "let", "mut", "const", "self", "while", "fn", "if", "else", "return", "break", "continue",
    "loop", "for", "in", "match", "struct", "enum", "impl", "trait", "pub", "use", "mod", "as",
    "type", "where", "true", "false", "null", "static", "async", "await", "move", "ref", "unsafe",
];

/// Operators are ordered from longest to shortest.
const OPERATORS: &[&str] = &[
    "<<=", ">>=", "...", "&&=", "||=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "==", "!=",
    "<=", ">=", "<<", ">>", "&&", "||", "++", "--", "->", "=>", "::", "..", "**", "//", "??", "?.",
    "+", "-", "*", "/", "%", "=", "<", ">", "!", "&", "|", "^", "~",
];

/// Characters that are considered punctuation/symbols.
const SYMBOLS: &[char] = &[',', ';', ':', '.', '?', '@', '#', '$', '\\', '`'];

/// Characters that represent opening or closing delimiters.
const DELIMITERS: &[char] = &['(', ')', '[', ']', '{', '}'];

pub struct Lexer {
    /// Input source
    input: Vec<char>,

    /// Position in the stream
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
        }
    }

    pub fn read_char(&mut self) -> Option<&char> {
        if self.position >= self.input.len() {
            return None;
        }

        let ch = self.input.get(self.position);
        self.position += 1;

        ch
    }

    pub fn char(&self) -> Option<&char> {
        self.input.get(self.position)
    }

    fn peek_char(&self, offset: usize) -> Option<char> {
        self.input.get(self.position + offset).copied()
    }

    fn is_eof(&self) -> bool {
        self.position >= self.input.len()
    }

    fn starts_with(&self, value: &str) -> bool {
        let chars: Vec<char> = value.chars().collect();

        self.input[self.position..].starts_with(&chars)
    }

    fn skip_whitespace(&mut self) {
        while let Some(&ch) = self.char() {
            if !ch.is_whitespace() {
                break;
            }

            self.position += 1;
        }
    }

    pub fn read_alnum_word(&mut self) -> String {
        let mut word = String::new();

        while let Some(&ch) = self.char() {
            if !ch.is_alphanumeric() && ch != '_' {
                break;
            }

            word.push(ch);
            self.position += 1;
        }

        word
    }

    /// Reads a string surrounded by the specified delimiter.
    pub fn read_string_within_delimiters(&mut self, delim: char) -> Result<String, LexerError> {
        let mut string = String::new();
        let start_pos = self.position;

        // Consume opening delimiter.
        self.position += 1;

        while let Some(&ch) = self.char() {
            self.position += 1;

            if ch == delim {
                return Ok(string);
            }

            if ch == '\\' {
                let Some(&next) = self.char() else {
                    return Err(LexerError::new(
                        Span::new(start_pos, self.position),
                        LexerErrorType::UnterminatedEscapeSequence,
                    ));
                };

                self.position += 1;

                match next {
                    'n' => string.push('\n'),
                    't' => string.push('\t'),
                    'r' => string.push('\r'),
                    '\\' => string.push('\\'),
                    '"' => string.push('"'),
                    '\'' => string.push('\''),
                    '0' => string.push('\0'),

                    seq => {
                        return Err(LexerError::new(
                            Span::new(self.position - 2, self.position),
                            LexerErrorType::UnknownEscapeSequence(seq),
                        ));
                    }
                }
            } else {
                string.push(ch);
            }
        }

        Err(LexerError::new(
            Span::new(start_pos, self.position),
            LexerErrorType::UnterminatedString,
        ))
    }

    /// Reads an integer or decimal number.
    pub fn read_number(&mut self) -> Result<String, LexerError> {
        let mut number = String::new();

        // Integer portion.
        while let Some(&ch) = self.char() {
            if !ch.is_ascii_digit() {
                break;
            }

            number.push(ch);
            self.position += 1;
        }

        // Decimal portion.
        // Avoid consuming the first dot of a range operator.
        if self.char() == Some(&'.') && self.peek_char(1).is_some_and(|ch| ch.is_ascii_digit()) {
            number.push('.');
            self.position += 1;

            while let Some(&ch) = self.char() {
                if !ch.is_ascii_digit() {
                    break;
                }

                number.push(ch);
                self.position += 1;
            }
        }

        // Scientific notation: 1e10, 1.5e-3, etc.
        if matches!(self.char(), Some('e' | 'E')) {
            let exponent_start = self.position;
            let mut exponent = String::new();

            exponent.push(self.input[self.position]);
            self.position += 1;

            if matches!(self.char(), Some('+' | '-')) {
                exponent.push(self.input[self.position]);
                self.position += 1;
            }

            let digit_start = self.position;

            while let Some(&ch) = self.char() {
                if !ch.is_ascii_digit() {
                    break;
                }

                exponent.push(ch);
                self.position += 1;
            }

            if self.position == digit_start {
                self.position = exponent_start;
            } else {
                number.push_str(&exponent);
            }
        }

        Ok(number)
    }

    /// Reads the longest matching operator.
    fn read_operator(&mut self) -> Option<String> {
        for &operator in OPERATORS {
            if self.starts_with(operator) {
                self.position += operator.chars().count();
                return Some(operator.to_string());
            }
        }

        None
    }

    /// Reads a line comment: // ...
    fn skip_line_comment(&mut self) {
        while let Some(&ch) = self.char() {
            if ch == '\n' {
                break;
            }

            self.position += 1;
        }
    }

    /// Reads a block comment: /* ... */
    fn skip_block_comment(&mut self) {
        self.position += 2;

        let mut depth = 1usize;

        while !self.is_eof() {
            if self.starts_with("/*") {
                depth += 1;
                self.position += 2;
            } else if self.starts_with("*/") {
                depth -= 1;
                self.position += 2;

                if depth == 0 {
                    break;
                }
            } else {
                self.position += 1;
            }
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Vec<LexerError>> {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        while !self.is_eof() {
            self.skip_whitespace();

            if self.is_eof() {
                break;
            }

            let start_pos = self.position;
            let ch = self.char().copied().unwrap();

            // Comments
            if self.starts_with("//") {
                self.skip_line_comment();
                continue;
            }

            if self.starts_with("/*") {
                self.skip_block_comment();
                continue;
            }

            // Identifiers and keywords
            if ch.is_alphabetic() || ch == '_' {
                let word = self.read_alnum_word();

                let kind = if KEYWORDS.contains(&word.as_str()) {
                    TokenKind::Keyword(word)
                } else if word.len() == 1 && word == "_" {
                    TokenKind::Wildcard
                } else {
                    TokenKind::Identifier(word)
                };

                tokens.push(Token::new(Span::new(start_pos, self.position), kind));

                continue;
            }

            // Numbers
            if ch.is_ascii_digit() {
                match self.read_number() {
                    Ok(num) => tokens.push(Token::new(
                        Span::new(start_pos, self.position),
                        TokenKind::Number(num),
                    )),

                    Err(err) => errors.push(err),
                }

                continue;
            }

            // Strings
            if ch == '"' || ch == '\'' {
                match self.read_string_within_delimiters(ch) {
                    Ok(str) => tokens.push(Token::new(
                        Span::new(start_pos, self.position),
                        TokenKind::String(str),
                    )),

                    Err(err) => errors.push(err),
                }

                continue;
            }

            // Delimiters
            if DELIMITERS.contains(&ch) {
                self.position += 1;

                tokens.push(Token::new(
                    Span::new(start_pos, self.position),
                    TokenKind::Delim(ch.to_string()),
                ));

                continue;
            }

            // Operators (longest match first)
            if let Some(operator) = self.read_operator() {
                tokens.push(Token::new(
                    Span::new(start_pos, self.position),
                    TokenKind::Op(operator),
                ));

                continue;
            }

            // Symbols
            if SYMBOLS.contains(&ch) {
                self.position += 1;

                tokens.push(Token::new(
                    Span::new(start_pos, self.position),
                    TokenKind::Symbol(ch.to_string()),
                ));

                continue;
            }

            // Unknown character
            self.position += 1;

            tokens.push(Token::new(
                Span::new(start_pos, self.position),
                TokenKind::Unknown,
            ));
        }

        tokens.push(Token::new(
            Span::new(self.position, self.position),
            TokenKind::EOF,
        ));

        if errors.len() > 0 {
            Err(errors)
        } else {
            Ok(tokens)
        }
    }
}
