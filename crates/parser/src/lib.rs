use lexer::token::{Token, TokenKind};
use span::Span;

use crate::{
    expressions::{
        Expression, ExpressionKind, identifier::Identifier, tuple::Tuple, unit::Unit,
        wildcard::Wildcard,
    },
    function_header::{FnArg, FunctionHeader},
    parse_error::{ParserError, ParserErrorType},
    statements::r#let::Let,
    types::{Type, TypeKind, simpleton::Simpleton},
    visibility_modifier::VisibilityModifier,
};

pub mod expression_tags;
pub mod expressions;
pub mod function_header;
pub mod parse_error;
pub mod statements;
pub mod types;
pub mod visibility_modifier;

pub struct Parser {
    input_tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            input_tokens: tokens,
            position: 0,
        }
    }

    fn current(&self) -> Result<&Token, ParserError> {
        self.input_tokens.get(self.position).ok_or(ParserError::new(
            Span::new(self.input_tokens.len(), self.input_tokens.len()),
            ParserErrorType::UnexpectedEOF,
        ))
    }

    fn change_position(&mut self, by: i8) {
        if by == 0 {
            return;
        }

        if by > 0 {
            self.position += <i8 as TryInto<usize>>::try_into(by).unwrap();
        } else {
            self.position -= <i8 as TryInto<usize>>::try_into(by.abs()).unwrap();
        }
    }

    fn next(&mut self) -> Result<&Token, ParserError> {
        let position = self.position;
        self.position += 1;

        self.input_tokens.get(position).ok_or(ParserError::new(
            Span::new(self.input_tokens.len(), self.input_tokens.len()),
            ParserErrorType::UnexpectedEOF,
        ))
    }

    fn ahead(&self) -> Option<&Token> {
        self.input_tokens.get(self.position + 1)
    }

    fn expect_symbol(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserError> {
        let token = self.next()?;

        if let TokenKind::Symbol(ref symbol) = token.kind
            && *symbol == target
        {
            return Ok(token);
        }

        Err(ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        ))
    }

    fn expect_delim(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserError> {
        let token = self.next()?;

        if let TokenKind::Delim(ref delim) = token.kind
            && *delim == target
        {
            return Ok(token);
        }

        Err(ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        ))
    }

    fn expect_op(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserError> {
        let token = self.next()?;

        if let TokenKind::Op(ref op) = token.kind
            && *op == target
        {
            return Ok(token);
        }

        Err(ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        ))
    }

    fn merge_span(span1: &Span, span2: &Span) -> Span {
        Span::new(span1.start(), span2.end())
    }

    fn parse_keyword(&mut self, keyword: Option<String>) -> Result<&Token, ParserError> {
        let token = self.next()?;

        if let TokenKind::Keyword(ref actual) = token.kind
            && keyword.as_ref().is_none_or(|expected| expected == actual)
        {
            return Ok(token);
        }

        Err(ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                format!(
                    "{}",
                    Token::without_location(TokenKind::Keyword(keyword.unwrap_or_default()))
                ),
                format!("{}", token),
            ),
        ))
    }

    pub fn parse_visibility_modifier(&mut self) -> Result<VisibilityModifier, ParserError> {
        if let Ok(token) = self.current()
            && let TokenKind::Keyword(ref keyword) = token.kind
            && keyword == "pub"
        {
            let token = token.clone();
            self.change_position(1);
            return Ok(VisibilityModifier::Public(token));
        }

        Ok(VisibilityModifier::Default)
    }

    pub fn parse_primary_type(&mut self) -> Result<Type, ParserError> {
        let token = self.next()?;

        match token.kind {
            TokenKind::Identifier(_) => Ok(Type::new(
                TypeKind::Simpleton(Simpleton {
                    name: token.clone(),
                }),
                token.span.clone(),
            )),

            _ => Err(ParserError::new(
                token.span.clone(),
                ParserErrorType::UnexpectedToken(format!("{}", token)),
            )),
        }
    }

    pub fn parse_type(&mut self) -> Result<Type, ParserError> {
        self.parse_primary_type()
    }

    pub fn parse_fn_arg(&mut self) -> Result<FnArg, ParserError> {
        let name = self.next()?.clone();

        if !matches!(name.kind, TokenKind::Identifier(..)) {
            return Err(ParserError::new(
                name.span.clone(),
                ParserErrorType::ExpectedToken("parameter name".to_string(), format!("{}", name)),
            ));
        }

        let mut parsed_type: Option<Type> = None;

        if let Ok(token) = self.current()
            && let TokenKind::Symbol(ref symbol) = token.kind
            && symbol == ":"
        {
            self.change_position(1);

            parsed_type = Some(self.parse_type()?);
        }

        Ok(FnArg {
            name: name.clone(),
            ty: parsed_type,
        })
    }

    pub fn parse_function_header(&mut self) -> Result<FunctionHeader, ParserError> {
        let visibility_modifier = self.parse_visibility_modifier()?;

        let fn_token = self.parse_keyword(Some("fn".to_string()))?.clone();

        let name_token = self.next()?.clone();

        if !matches!(name_token.kind, TokenKind::Identifier(_)) {
            return Err(ParserError::new(
                name_token.span.clone(),
                ParserErrorType::ExpectedToken(
                    "function name".to_string(),
                    format!("{}", name_token),
                ),
            ));
        }

        let opening_brace = self.expect_delim("(".to_string(), None)?.clone();

        let mut parameters = Vec::new();

        loop {
            if matches!(
                self.current()?.kind,
                TokenKind::Delim(ref delim) if delim == ")"
            ) {
                break;
            }

            parameters.push(self.parse_fn_arg()?);

            if matches!(
                self.current()?.kind,
                TokenKind::Symbol(ref symbol) if symbol == ","
            ) {
                self.change_position(1);

                if matches!(
                    self.current()?.kind,
                    TokenKind::Delim(ref delim) if delim == ")"
                ) {
                    break;
                }
            } else {
                break;
            }
        }

        let closing_brace = self.expect_delim(")".to_string(), None)?.clone();

        let mut output_type = None;

        if let TokenKind::Op(ref op) = self.current()?.kind
            && op == "->"
        {
            self.change_position(1);
            output_type = Some(self.parse_type()?);
        }

        Ok(FunctionHeader {
            name: name_token,
            fn_keyword: fn_token,
            visibility_modifier,
            opening_brace,
            parameters,
            closing_brace,
            output_type,
        })
    }

    pub fn parse_expression(&mut self) -> Result<Expression, ParserError> {
        self.parse_primary_expression()
    }

    pub fn parse_primary_expression(&mut self) -> Result<Expression, ParserError> {
        let current = self.current()?.clone();

        match current.kind {
            TokenKind::Identifier(ref ident) => {
                let ident_token = self.next()?;

                if ident == "_" {
                    return Ok(Expression::new(
                        ident_token.span.clone(),
                        ExpressionKind::Wildcard(Wildcard {
                            wildcard_token: ident_token.clone(),
                        }),
                    ));
                }

                Ok(Expression::new(
                    ident_token.span.clone(),
                    ExpressionKind::Identifier(Identifier {
                        ident_token: ident_token.clone(),
                    }),
                ))
            }

            TokenKind::Delim(ref delim) => match delim.as_str() {
                "(" => {
                    if let Some(next) = self.ahead()
                        && let TokenKind::Delim(ref closing_delim) = next.kind
                        && closing_delim == ")"
                    {
                        return Ok(Expression::new(
                            Self::merge_span(&current.span, &next.span),
                            ExpressionKind::Unit(Unit {
                                opening_paren: self.next()?.clone(),
                                closing_paren: self.next()?.clone(),
                            }),
                        ));
                    }

                    let opening_paren = self.next()?.clone();

                    let mut elements = Vec::new();

                    loop {
                        let expr = self.parse_expression()?;

                        elements.push(expr);

                        if let TokenKind::Symbol(ref symbol) = self.current()?.kind
                            && symbol == ","
                        {
                            self.change_position(1);
                        } else {
                            break;
                        }

                        if let TokenKind::Delim(ref delim) = self.current()?.kind
                            && delim == ")"
                        {
                            break;
                        }
                    }

                    let closing_paren = self.expect_delim(")".to_string(), None)?;

                    Ok(Expression::new(
                        Self::merge_span(&current.span, &closing_paren.span),
                        ExpressionKind::Tuple(Tuple {
                            opening_paren: opening_paren.clone(),
                            elements,
                            closing_paren: closing_paren.clone(),
                        }),
                    ))
                }

                _ => Err(ParserError::new(
                    current.span.clone(),
                    ParserErrorType::UnexpectedToken(format!("{}", current)),
                )),
            },

            _ => Err(ParserError::new(
                current.span.clone(),
                ParserErrorType::UnexpectedToken(format!("{}", current)),
            )),
        }
    }

    pub fn parse_let_statement(&mut self) -> Result<Let, ParserError> {
        let let_token = self.parse_keyword(Some("let".to_string()))?.clone();
        let mut mut_token: Option<Token> = None;

        {
            let current_token = self.current()?;

            if let TokenKind::Keyword(ref kword) = current_token.kind
                && kword == "mut"
            {
                mut_token = Some(current_token.clone());
            }
        }

        let assign = self.parse_expression()?;

        let mut eq_token = None;
        let mut expr = None;

        {
            if let Ok(token) = self.current()
                && let TokenKind::Op(ref op) = token.kind
                && op == "="
            {
                eq_token = Some(token.clone());

                self.change_position(1);

                expr = Some(self.parse_expression()?);
            }
        }

        Ok(Let {
            let_token,
            assign,
            mut_token,
            eq_token,
            expr,
        })
    }

    pub fn parse(&mut self) {
        println!("{:#?}", self.parse_let_statement());
    }
}
