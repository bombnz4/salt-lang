use std::collections::{HashMap, HashSet};

use parser::{
    expressions::{Expression, ExpressionKind},
    function_header::FunctionHeader,
    parse_error::{ParserError, ParserErrorCollected, ParserErrorType},
    patterns::{Pattern, PatternKind},
    safety_modifier::SafetyModifier,
    statements::{Statement, StatementKind},
    tree::SyntaxTree,
    types::{Type, TypeKind, function_type::FunctionType, slice::SliceType},
};
use span::Span;

use crate::{
    type_owner::TypeOwner,
    visitor::{SyntaxTreeVisitor, Visitor},
};

pub mod type_owner;
pub mod visitor;

macro_rules! new_type {
    ($ty:expr, $sp:expr) => {
        Type::new($ty, $sp.span.clone())
    };
}

pub struct Analyzer<'syntax_tree> {
    pub local_stack: HashMap<String, Vec<TypeOwner>>,
    pub type_stack: HashMap<TypeOwner, Type>,
    pub current_scope: usize,
    pub scopes: Vec<Vec<String>>,
    pub errors: ParserErrorCollected,
    pub syntax_tree: &'syntax_tree SyntaxTree,
}

impl<'syntax_tree> Analyzer<'syntax_tree> {
    pub fn new(syntax_tree: &'syntax_tree SyntaxTree) -> Self {
        Self {
            local_stack: HashMap::new(),
            type_stack: HashMap::new(),
            current_scope: 0,
            scopes: Vec::from([Vec::new()]),
            errors: Vec::new(),
            syntax_tree,
        }
    }

    pub fn enter_scope(&mut self) {
        self.current_scope += 1;

        if let Some(names) = self.scopes.get_mut(self.current_scope) {
            names.clear();
        } else {
            self.scopes.insert(self.current_scope, Vec::new());
        }
    }

    pub fn exit_scope(&mut self) {
        if let Some(names) = self.scopes.get(self.current_scope) {
            for name in names {
                self.local_stack
                    .entry(name.to_string())
                    .and_modify(|owners| {
                        if let Some(type_owner) = owners.pop() {
                            self.type_stack.remove(&type_owner);
                        }
                    });
            }
        }

        self.current_scope -= 1;
    }

    pub fn allocate_local(&mut self, local: String) -> TypeOwner {
        self.local_stack.entry(local.clone()).or_insert(Vec::new());

        let id = TypeOwner::Local(
            local.clone(),
            self.local_stack
                .get(&local)
                .and_then(|locals| Some(locals.len()))
                .unwrap_or(0),
        );

        self.scopes
            .get_mut(self.current_scope)
            .unwrap()
            .push(local.clone());
        self.local_stack
            .entry(local)
            .and_modify(|locals| locals.push(id.clone()));

        id
    }

    pub fn allocate_function(&mut self, fn_header: &FunctionHeader) -> TypeOwner {
        let name = fn_header.name.as_literal().to_string();

        self.local_stack.entry(name.clone()).or_insert(Vec::new());

        let id = TypeOwner::LocalFunction {
            name: name.clone(),
            index: self
                .local_stack
                .get(&name)
                .and_then(|locals| Some(locals.len()))
                .unwrap_or(0),
            visibility: fn_header.visibility_modifier.clone(),
            safety: fn_header.safety_modifier.clone(),
        };

        self.scopes
            .get_mut(self.current_scope)
            .unwrap()
            .push(name.clone());
        self.local_stack
            .entry(name)
            .and_modify(|locals| locals.push(id.clone()));

        id
    }

    pub fn set_local_type(&mut self, type_owner: TypeOwner, ty: Type) {
        if let TypeOwner::LocalFunction {
            name,
            index,
            visibility,
            safety,
        } = &type_owner
        {
            if let SafetyModifier::Default = safety {
                let unsafe_info = match self.check_for_unsafe_types(&ty) {
                    Some(types) => types
                        .iter()
                        .map(|t| (t.span.clone(), t.to_simple_str()))
                        .collect(),
                    None => Vec::new(),
                };

                for (span, name) in unsafe_info {
                    self.errors.push(ParserError::new(
                        span,
                        ParserErrorType::UnsafeTypeInWrongContext(name),
                    ));
                }
            }
        }

        self.type_stack.insert(type_owner, ty);
    }

    pub fn collect_types(&mut self) {
        let syntax_tree = self.syntax_tree;

        SyntaxTreeVisitor::visit_tree(syntax_tree, self);
    }

    pub fn infer_type_from_expr(&mut self, expr: &Expression) -> Result<Type, ()> {
        match expr.kind {
            ExpressionKind::Unit(_) => Ok(new_type!(TypeKind::Unit, expr)),
            ExpressionKind::NumberLiteral(_) => Ok(new_type!(TypeKind::Number, expr)),
            ExpressionKind::Wildcard(_) => Ok(new_type!(TypeKind::Unit, expr)),
            ExpressionKind::StringLiteral(_) => Ok(new_type!(TypeKind::String, expr)),
            ExpressionKind::Identifier(ref ident) => {
                println!("{:#?}", self.local_stack);

                if let Some(stack) = self.local_stack.get(ident.ident_token.as_literal())
                    && let Some(last) = stack.last()
                {
                    Ok(self.type_stack.get(last).cloned().ok_or(())?)
                } else {
                    self.errors.push(ParserError::new(
                        ident.ident_token.span.clone(),
                        ParserErrorType::UnknownLocal(format!("{}", ident.ident_token.to_string())),
                    ));

                    Err(())
                }
            }
            ExpressionKind::Call(ref call) => {
                let caller_ty = self.infer_type_from_expr(&call.caller)?;

                if let TypeKind::Function(ref function_type) = caller_ty.kind {
                    let arguments = call
                        .arguments
                        .iter()
                        .map(|arg| {
                            self.infer_type_from_expr(arg)
                                .unwrap_or(Type::new(TypeKind::Unknown, arg.span.clone()))
                        })
                        .collect::<Vec<_>>();

                    if arguments != function_type.arguments {
                        let span = Span::new(
                            call.opening_paren.span.start(),
                            call.closing_paren.span.end(),
                        );

                        self.errors.push(ParserError::new(
                            span.clone(),
                            ParserErrorType::MismatchedArguments(
                                format!("`{}`", call.caller.kind.to_string()),
                                format!(
                                    "({})",
                                    function_type
                                        .arguments
                                        .iter()
                                        .map(|arg| arg.to_simple_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ),
                                format!(
                                    "({})",
                                    arguments
                                        .iter()
                                        .map(|arg| arg.to_simple_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ),
                            ),
                        ));
                    }

                    return Ok(*function_type.return_type.clone());
                } else {
                    self.errors.push(ParserError::new(
                        call.caller.span.clone(),
                        ParserErrorType::NonCallableType(caller_ty.to_simple_str()),
                    ));

                    self.errors.push(ParserError::new(
                        call.caller.span.clone(),
                        ParserErrorType::ExpectedType(
                            "function".to_string(),
                            caller_ty.to_simple_str(),
                        ),
                    ));

                    Err(())
                }
            }

            ExpressionKind::Slice(ref slice) => {
                let slice_span = Span::new(
                    slice.opening_bracket.span.start(),
                    slice.closing_bracket.span.end(),
                );
                let element_ty = slice
                    .elements
                    .first()
                    .and_then(|e| {
                        Some(
                            self.infer_type_from_expr(e)
                                .unwrap_or(Type::new(TypeKind::Unknown, e.span.clone())),
                        )
                    })
                    .or(Some(Type::new(TypeKind::Unit, slice_span.clone())))
                    .ok_or(())?;

                for elem in &slice.elements {
                    let expr_ty = self
                        .infer_type_from_expr(elem)
                        .unwrap_or(Type::new(TypeKind::Unknown, elem.span.clone()));

                    if expr_ty != element_ty {
                        self.errors.push(ParserError::new(
                            elem.span.clone(),
                            ParserErrorType::ExpectedType(
                                element_ty.to_simple_str(),
                                expr_ty.to_simple_str(),
                            ),
                        ));
                    }
                }

                Ok(Type::new(
                    TypeKind::Slice(SliceType {
                        opening_bracket_token: slice.opening_bracket.clone(),
                        element_type: Box::new(element_ty),
                        closing_bracket_token: slice.closing_bracket.clone(),
                    }),
                    slice_span,
                ))
            }

            ExpressionKind::Tuple(ref tuple) => {
                todo!()
            }

            ExpressionKind::Path(ref path) => {
                todo!()
            }
        }
    }

    pub fn check_type_validity(&mut self, ty: &Type) -> bool {
        match ty.kind {
            TypeKind::String => true,
            TypeKind::Number => true,
            TypeKind::Unit => true,
            TypeKind::CompilerInfer => true,
            TypeKind::Unknown => false,
            TypeKind::Simpleton(ref simpleton) => {
                if let Some(stack) = self.local_stack.get(simpleton.name.as_literal())
                    && let Some(last) = stack.last()
                    && let Some(_) = self.type_stack.get(last)
                {
                    true
                } else {
                    self.errors.push(ParserError::new(
                        ty.span.clone(),
                        ParserErrorType::UnknownType(simpleton.name.to_string()),
                    ));

                    false
                }
            }
            TypeKind::Slice(ref slice) => self.check_type_validity(&slice.element_type),
            TypeKind::Unsafe(ref unsafe_ty) => self.check_type_validity(&unsafe_ty.ty),
            TypeKind::Struct(ref struct_ty) => {
                let mut ok = true;

                for ty in struct_ty.struct_stmt.entries.iter() {
                    ok &= self.check_type_validity(&ty.entry_type); 
                }

                ok
            }

            // TODO: Fix and check
            TypeKind::Function(..) => true,
            TypeKind::Tuple(..) => true,
        }
    }

    pub fn check_for_unsafe_types<'a>(&'a self, ty: &'a Type) -> Option<Vec<&'a Type>> {
        match ty.kind {
            TypeKind::Unsafe(_) => Some(vec![ty]),
            TypeKind::CompilerInfer => None,
            TypeKind::Number => None,
            TypeKind::Function(ref function_type) => {
                let mut unsafe_types = Vec::new();

                for arg in &function_type.arguments {
                    unsafe_types
                        .append(&mut self.check_for_unsafe_types(arg).unwrap_or(Vec::new()));
                }

                if unsafe_types.len() > 0 {
                    Some(unsafe_types)
                } else {
                    None
                }
            }

            TypeKind::Simpleton(ref simpleton) => self
                .local_stack
                .get(&simpleton.name.as_literal().to_string())
                .and_then(|arr| {
                    arr.last()
                        .and_then(|e| self.type_stack.get(e))
                        .and_then(|e| self.check_for_unsafe_types(e))
                }),

            TypeKind::Slice(ref slice) => self.check_for_unsafe_types(&slice.element_type),
            TypeKind::String => None,
            TypeKind::Tuple(ref tuple) => None,
            TypeKind::Unit => None,
            TypeKind::Unknown => Some(vec![ty]),
            TypeKind::Struct(ref struct_ty) => {
                let mut unsafe_types = Vec::new();

                for e in struct_ty.struct_stmt.entries.iter() {
                    if let Some(mut other) = self.check_for_unsafe_types(&e.entry_type) {
                        unsafe_types.append(&mut other);
                    };
                }

                if unsafe_types.len() > 0 {
                    Some(unsafe_types)
                } else {
                    None
                }
            }
        }
    }
}

impl Visitor for Analyzer<'_> {
    fn visit_stmt(&mut self, stmt: &Statement) {
        match stmt.kind {
            StatementKind::Let(ref let_statement) => {
                if let PatternKind::Tuple(ref tuple) = let_statement.assign.kind {
                    for elem in &tuple.elements {
                        let PatternKind::Ident(ref ident_pat) = elem.kind else {
                            unreachable!()
                        };
                        let ident_name = ident_pat.ident_token.as_literal().to_string();
                        let id = self.allocate_local(ident_name);
                        let mut ident_ty = None;

                        let ty = if let Some(ref ident_type) = ident_pat.ident_type {
                            self.check_type_validity(&ident_type);
                            ident_type.clone()
                        } else if let Some(ref expr) = let_statement.expr {
                            ident_ty = Some(match self.infer_type_from_expr(&expr) {
                                Ok(r) => r,
                                Err(_) => Type::new(
                                    TypeKind::CompilerInfer,
                                    ident_pat.ident_token.span.clone(),
                                ),
                            });

                            ident_ty.as_ref().unwrap().clone()
                        } else {
                            Type::new(TypeKind::CompilerInfer, ident_pat.ident_token.span.clone())
                        };

                        self.set_local_type(
                            id,
                            if let Some(ref ident_type) = ident_pat.ident_type {
                                ident_type.clone()
                            } else {
                                Type::new(TypeKind::CompilerInfer, elem.span.clone())
                            },
                        );

                        if let Some(ref expr) = let_statement.expr {
                            if let Some(ref expr_ty) = ident_ty
                                && ty != *expr_ty
                            {
                                self.errors.push(ParserError::new(
                                    expr.span.clone(),
                                    ParserErrorType::ExpectedType(
                                        format!("{}", ty.to_simple_str()),
                                        format!("{}", expr_ty.to_simple_str()),
                                    ),
                                ));
                            }
                        }
                    }
                } else if matches!(let_statement.assign.kind, PatternKind::Ident(_)) {
                    let PatternKind::Ident(ref ident_pat) = let_statement.assign.kind else {
                        unreachable!()
                    };
                    let ident_name = ident_pat.ident_token.as_literal().to_string();
                    let id = self.allocate_local(ident_name);
                    let mut ident_ty = None;

                    let ty = if let Some(ref ident_type) = ident_pat.ident_type {
                        ident_type.clone()
                    } else if let Some(ref expr) = let_statement.expr {
                        ident_ty = Some(match self.infer_type_from_expr(&expr) {
                            Ok(r) => r,
                            Err(_) => Type::new(
                                TypeKind::CompilerInfer,
                                ident_pat.ident_token.span.clone(),
                            ),
                        });

                        ident_ty.as_ref().unwrap().clone()
                    } else {
                        Type::new(TypeKind::CompilerInfer, ident_pat.ident_token.span.clone())
                    };

                    self.set_local_type(id, ty.clone());

                    if let Some(ref expr) = let_statement.expr {
                        if let Some(ref expr_ty) =
                            ident_ty.or_else(|| self.infer_type_from_expr(expr).ok())
                            && ty != *expr_ty
                        {
                            self.errors.push(ParserError::new(
                                expr.span.clone(),
                                ParserErrorType::ExpectedType(
                                    format!("{}", ty.to_simple_str()),
                                    format!("{}", expr_ty.to_simple_str()),
                                ),
                            ));
                        }
                    }
                }

                println!("{:#?}", self.type_stack);
            }

            StatementKind::Function(ref fn_statement) => {
                let arguments_typed = fn_statement
                    .function_header
                    .parameters
                    .iter()
                    .map(|p| {
                        p.ty.clone().unwrap_or_else(|| {
                            self.errors.push(ParserError::new(
                                p.name.span.clone(),
                                ParserErrorType::UntypedFnParameter(p.name.to_string()),
                            ));

                            Type::new(TypeKind::Unknown, p.name.span.clone())
                        })
                    })
                    .collect();

                for arg in &arguments_typed {
                    self.check_type_validity(arg);
                }

                let local = self.allocate_function(&fn_statement.function_header);

                self.set_local_type(
                    local,
                    Type::new(
                        TypeKind::Function(FunctionType {
                            arguments: arguments_typed,
                            return_type: Box::new(
                                fn_statement.function_header.output_type.clone().unwrap_or(
                                    Type::new(
                                        TypeKind::Unit,
                                        fn_statement.function_header.closing_brace.span.clone(),
                                    ),
                                ),
                            ),
                        }),
                        fn_statement.function_header.span(),
                    ),
                );
            }

            StatementKind::Struct(ref struct_stmt) => {
                
            }
        }
    }

    fn on_scope_enter(&mut self) {
        self.enter_scope();
    }

    fn on_scope_exit(&mut self) {
        self.exit_scope();
    }
}
