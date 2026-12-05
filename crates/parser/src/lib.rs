use core::num;

use lexer::token::{Token, TokenKind};
use span::Span;

use crate::{
    block::Block,
    expressions::{
        Expression, ExpressionKind, call::Call, identifier::Identifier, number::NumberLiteral,
        slice::Slice, string::StringLiteral, tuple::Tuple, unit::Unit, wildcard::Wildcard,
    },
    function_header::{FnArg, FunctionHeader},
    parse_error::{ParserError, ParserErrorCollected, ParserErrorType},
    statements::{Statement, StatementKind, function::Function, r#let::Let},
    types::{Type, TypeKind, simpleton::Simpleton},
    visibility_modifier::VisibilityModifier,
};

pub mod block;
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

    fn current(&self) -> Result<&Token, ParserErrorCollected> {
        self.input_tokens
            .get(self.position)
            .ok_or(vec![ParserError::new(
                Span::new(self.input_tokens.len(), self.input_tokens.len()),
                ParserErrorType::UnexpectedEOF,
            )])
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

    fn next(&mut self) -> Result<&Token, ParserErrorCollected> {
        let position = self.position;
        self.position += 1;

        self.input_tokens.get(position).ok_or(vec![ParserError::new(
            Span::new(self.input_tokens.len(), self.input_tokens.len()),
            ParserErrorType::UnexpectedEOF,
        )])
    }

    fn ahead(&self) -> Option<&Token> {
        self.input_tokens.get(self.position + 1)
    }

    fn expect_symbol(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserErrorCollected> {
        let token = self.next()?;

        if let TokenKind::Symbol(ref symbol) = token.kind
            && *symbol == target
        {
            return Ok(token);
        }

        Err(vec![ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        )])
    }

    fn expect_delim(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserErrorCollected> {
        let token = self.next()?;

        if let TokenKind::Delim(ref delim) = token.kind
            && *delim == target
        {
            return Ok(token);
        }

        Err(vec![ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        )])
    }

    fn expect_op(
        &mut self,
        target: String,
        optional_error: Option<String>,
    ) -> Result<&Token, ParserErrorCollected> {
        let token = self.next()?;

        if let TokenKind::Op(ref op) = token.kind
            && *op == target
        {
            return Ok(token);
        }

        Err(vec![ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                optional_error.unwrap_or(format!("`{}`", target)),
                format!("{}", token),
            ),
        )])
    }

    fn merge_span(span1: &Span, span2: &Span) -> Span {
        Span::new(span1.start(), span2.end())
    }

    fn parse_keyword(&mut self, keyword: Option<String>) -> Result<&Token, ParserErrorCollected> {
        let token = self.next()?;

        if let TokenKind::Keyword(ref actual) = token.kind
            && keyword.as_ref().is_none_or(|expected| expected == actual)
        {
            return Ok(token);
        }

        Err(vec![ParserError::new(
            token.span.clone(),
            ParserErrorType::ExpectedToken(
                format!(
                    "{}",
                    Token::without_location(TokenKind::Keyword(keyword.unwrap_or_default()))
                ),
                format!("{}", token),
            ),
        )])
    }

    fn describe_error<T>(
        result: Result<T, ParserErrorCollected>,
        description: ParserErrorType,
    ) -> Result<T, ParserErrorCollected> {
        result.map_err(|mut e| {
            e.push(ParserError::new(
                e.get(0).map(|e| e.span.clone()).unwrap_or(Span::new(0, 0)),
                description,
            ));

            e
        })
    }

    pub fn parse_let_statement(&mut self) -> Result<Let, ParserErrorCollected> {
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

        let assign = Self::describe_error(
            self.parse_expression(),
            ParserErrorType::ErrorWhile("parsing assign value".to_string()),
        )?;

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

    pub fn parse_visibility_modifier(
        &mut self,
    ) -> Result<VisibilityModifier, ParserErrorCollected> {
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

    pub fn parse_primary_type(&mut self) -> Result<Type, ParserErrorCollected> {
        let token = self.next()?;

        match token.kind {
            TokenKind::Identifier(_) => Ok(Type::new(
                TypeKind::Simpleton(Simpleton {
                    name: token.clone(),
                }),
                token.span.clone(),
            )),

            _ => Err(vec![ParserError::new(
                token.span.clone(),
                ParserErrorType::UnexpectedToken(format!("{}", token)),
            )]),
        }
    }

    pub fn parse_type(&mut self) -> Result<Type, ParserErrorCollected> {
        self.parse_primary_type()
    }

    pub fn parse_fn_arg(&mut self) -> Result<FnArg, ParserErrorCollected> {
        let name = self.next()?.clone();

        if !matches!(name.kind, TokenKind::Identifier(..)) {
            return Err(vec![ParserError::new(
                name.span.clone(),
                ParserErrorType::ExpectedToken("parameter name".to_string(), format!("{}", name)),
            )]);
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

    pub fn parse_block(&mut self) -> Result<Block, ParserErrorCollected> {
        let opening_brace_token = self.expect_delim("{".to_string(), None)?.clone();
        let mut statements = Vec::new();

        loop {
            if let TokenKind::Delim(ref delim) = self.current()?.kind
                && delim == "}"
            {
                break;
            }

            statements.push(self.parse_statement()?);
        }

        let closing_brace_token = self.expect_delim("}".to_string(), None)?.clone();

        Ok(Block {
            opening_brace: opening_brace_token,
            statements,
            closing_brace: closing_brace_token,
        })
    }

    pub fn parse_function_header(&mut self) -> Result<FunctionHeader, ParserErrorCollected> {
        let visibility_modifier = self.parse_visibility_modifier()?;

        let fn_token = self.parse_keyword(Some("fn".to_string()))?.clone();

        let name_token = self.next()?.clone();

        if !matches!(name_token.kind, TokenKind::Identifier(_)) {
            return Err(vec![ParserError::new(
                name_token.span.clone(),
                ParserErrorType::ExpectedToken(
                    "function name".to_string(),
                    format!("{}", name_token),
                ),
            )]);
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

    pub fn parse_function(&mut self) -> Result<Function, ParserErrorCollected> {
        let header = self.parse_function_header()?;
        let block = self.parse_block()?;

        Ok(Function {
            function_header: header,
            block,
        })
    }

    pub fn parse_statement(&mut self) -> Result<Statement, ParserErrorCollected> {
        let token = self.current()?.clone();

        match &token.kind {
            TokenKind::Keyword(keyword) if keyword == "let" => {
                let let_statement = self.parse_let_statement()?;
                let semi = self.expect_symbol(";".to_string(), None)?;

                let span = Self::merge_span(&let_statement.let_token.span, &semi.span);

                Ok(Statement::new(StatementKind::Let(let_statement), span))
            }

            _ => self.parse_top_level_statement(),
        }
    }

    pub fn parse_function_statement(&mut self) -> Result<Statement, ParserErrorCollected> {
        let function = self.parse_function()?;

        let start_span = match &function.function_header.visibility_modifier {
            VisibilityModifier::Default => &function.function_header.fn_keyword.span,
            VisibilityModifier::Public(pub_token) => &pub_token.span,
        };

        let span = Self::merge_span(start_span, &function.block.closing_brace.span);

        Ok(Statement::new(StatementKind::Function(function), span))
    }

    pub fn parse_top_level_statement(&mut self) -> Result<Statement, ParserErrorCollected> {
        let token = self.current()?.clone();

        match &token.kind {
            TokenKind::Keyword(keyword) if keyword == "pub" => {
                if let Some(next) = self.ahead()
                    && matches!(&next.kind, TokenKind::Keyword(k) if k == "fn")
                {
                    return self.parse_function_statement();
                }

                Err(vec![ParserError::new(
                    token.span.clone(),
                    ParserErrorType::UnexpectedToken(format!("{}", token)),
                )])
            }

            TokenKind::Keyword(keyword) if keyword == "fn" => self.parse_function_statement(),

            _ => Err(vec![ParserError::new(
                token.span.clone(),
                ParserErrorType::UnexpectedToken(format!("{}", token)),
            )]),
        }
    }

    pub fn parse_function_call(&mut self) -> Result<Expression, ParserErrorCollected> {
        let mut caller = self.parse_primary_expression()?;

        while let Ok(token) = self.current()
            && let TokenKind::Delim(ref delim) = token.kind
            && delim == "("
        {
            let opening_paren_token = self.expect_delim("(".to_string(), None)?.clone();
            let mut arguments = Vec::new();

            loop {
                if let TokenKind::Delim(ref delim) = self.current()?.kind
                    && delim == ")"
                {
                    break;
                }

                let expr = self.parse_expression()?;

                arguments.push(expr);

                if let TokenKind::Symbol(ref symbol) = self.current()?.kind
                    && symbol == ","
                {
                    self.change_position(1);
                } else {
                    break;
                }
            }

            let closing_paren_token = self.expect_delim(")".to_string(), None)?;

            caller = Expression::new(
                Self::merge_span(&caller.span, &closing_paren_token.span),
                ExpressionKind::Call(Call {
                    caller: Box::new(caller),
                    arguments,
                    opening_paren: opening_paren_token.clone(),
                    closing_paren: closing_paren_token.clone(),
                }),
            );
        }

        Ok(caller)
    }

    pub fn parse_expression(&mut self) -> Result<Expression, ParserErrorCollected> {
        Self::describe_error(
            self.parse_function_call(),
            ParserErrorType::ErrorWhile("parsing expression".to_string()),
        )
    }

    pub fn parse_primary_expression(&mut self) -> Result<Expression, ParserErrorCollected> {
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

                "[" => {
                    let opening_bracket = self.next()?.clone();
                    let mut elements = Vec::new();

                    loop {
                        if let TokenKind::Delim(ref delim) = self.current()?.kind
                            && delim == "]"
                        {
                            break;
                        }

                        let expr = self.parse_expression()?;

                        elements.push(expr);

                        if let TokenKind::Symbol(ref symbol) = self.current()?.kind
                            && symbol == ","
                        {
                            self.change_position(1);
                        } else {
                            break;
                        }
                    }

                    let closing_bracket = self.expect_delim("]".to_string(), None)?;

                    Ok(Expression::new(
                        Self::merge_span(&current.span, &closing_bracket.span),
                        ExpressionKind::Slice(Slice {
                            opening_bracket: opening_bracket.clone(),
                            elements,
                            closing_bracket: closing_bracket.clone(),
                        }),
                    ))
                }

                _ => Err(vec![ParserError::new(
                    current.span.clone(),
                    ParserErrorType::UnexpectedToken(format!("{}", current)),
                )]),
            },

            TokenKind::Number(ref number) => {
                self.change_position(1);

                Ok(Expression::new(
                    current.span,
                    ExpressionKind::NumberLiteral(NumberLiteral {
                        number: number.to_string(),
                    }),
                ))
            }

            TokenKind::String(ref string) => {
                self.change_position(1);

                Ok(Expression::new(
                    current.span,
                    ExpressionKind::StringLiteral(StringLiteral {
                        string: string.to_string(),
                    }),
                ))
            }

            _ => Err(vec![ParserError::new(
                current.span.clone(),
                ParserErrorType::UnexpectedToken(format!("{}", current)),
            )]),
        }
    }

    pub fn parse(&mut self) -> Result<Statement, ParserErrorCollected> {
        self.parse_top_level_statement()
    }
}
