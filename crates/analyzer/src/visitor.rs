use parser::{
    expressions::{Expression, ExpressionKind},
    patterns::{Pattern, PatternKind},
    statements::{Statement, StatementKind},
    tree::SyntaxTree,
    types::Type,
};

// pub struct VisitingContext<'visit_fn> {
//     pub visit_stmt: &'visit_fn mut dyn FnMut(&Statement) -> (),
//     pub visit_expr: &'visit_fn mut dyn FnMut(&Expression) -> (),
//     pub visit_pat: &'visit_fn mut dyn FnMut(&Pattern) -> (),
//     pub visit_type: &'visit_fn mut dyn FnMut(&Type) -> (),

//     pub on_scope_enter: &'visit_fn mut dyn FnMut() -> (),
//     pub on_scope_exit: &'visit_fn mut dyn FnMut() -> (),
// }

pub trait Visitor {
    fn visit_stmt(&mut self, stmt: &Statement) {}
    fn visit_expr(&mut self, expr: &Expression) {}
    fn visit_pat(&mut self, pat: &Pattern) {}
    fn visit_type(&mut self, r#type: Type) {}

    fn on_scope_enter(&mut self) {}
    fn on_scope_exit(&mut self) {}
}

pub struct SyntaxTreeVisitor;

impl SyntaxTreeVisitor {
    /// Visits a statement.
    pub fn visit_stmt(
        stmt: &Statement,
        visitor: &mut impl Visitor,
    ) {
        visitor.visit_stmt(stmt);

        match stmt.kind {
            StatementKind::Function(ref function) => {
                visitor.on_scope_enter();

                for stmt in &function.block.statements {
                    Self::visit_stmt(stmt, visitor);
                }

                visitor.on_scope_exit();
            }

            StatementKind::Let(ref let_statement) => {
                Self::visit_pattern(
                    &let_statement.assign,
                    visitor,
                );

                if let Some(ref expr) = let_statement.expr {
                    Self::visit_expr(expr, visitor);
                }
            }

            StatementKind::Struct(ref struct_stmt) => {}
        }
    }

    /// Visits an expression.
    pub fn visit_expr(
        expr: &Expression,
        visitor: &mut impl Visitor,
    ) {
        visitor.visit_expr(expr);

        match expr.kind {
            ExpressionKind::Call(ref call) => {
                Self::visit_expr(&*call.caller, visitor);

                for argument in &call.arguments {
                    Self::visit_expr(argument, visitor);
                }
            }

            ExpressionKind::Slice(ref slice) => {
                for elem in &slice.elements {
                    Self::visit_expr(elem, visitor);
                }
            }

            ExpressionKind::Tuple(ref tuple) => {
                for elem in &tuple.elements {
                    Self::visit_expr(elem, visitor);
                }
            }

            ExpressionKind::Identifier(_)
            | ExpressionKind::NumberLiteral(_)
            | ExpressionKind::Path(_)
            | ExpressionKind::StringLiteral(_)
            | ExpressionKind::Unit(_)
            | ExpressionKind::Wildcard(_) => {}
        }
    }

    /// Visits a pattern.
    pub fn visit_pattern(
        pattern: &Pattern,
        visitor: &mut impl Visitor,
    ) {
        match pattern.kind {
            PatternKind::Ident(ref ident) => {}
            PatternKind::Tuple(ref tuple) => {
                for elem in &tuple.elements {
                    Self::visit_pattern(elem, visitor);
                }
            }
        }
    }

    /// Visits a syntax tree.
    pub fn visit_tree(
        tree: &SyntaxTree,
        visitor: &mut impl Visitor,
    ) {
        for stmt in &tree.statements {
            Self::visit_stmt(
                stmt,
                visitor,
            );
        }
    }
}
