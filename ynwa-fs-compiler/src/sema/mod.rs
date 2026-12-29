use crate::ast::{
    BinOp, CallExpr, DecisionStmt, DomainLit, Expr, ExprKind, ForStmt, IfBranch, IfStmt, OrderBy,
    PlayerList, PlayerSide, Program, SortDirection, Spanned, Stmt, UnaryOp,
};
use crate::diagnostics::{Diagnostic, DiagnosticKind, Span};
use crate::ir::{
    CheckedDecisionStmt, CheckedExpr, CheckedExprKind, CheckedForStmt, CheckedHandler,
    CheckedIfBranch, CheckedIfStmt, CheckedOrderBy, CheckedStmt,
};
use crate::registry::{ActionArg, StdlibRegistry};
use crate::types::Type;
use std::collections::HashSet;

/// Maximum number of simultaneously active local variables per handler.
pub const MAX_LOCALS: usize = 150;

/// Pitch grid dimensions used for `region` bound checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridDimensions {
    pub columns: u32,
    pub rows: u32,
}

/// Everything semantic analysis needs besides the program itself.
#[derive(Debug, Clone)]
pub struct AnalysisConfig {
    pub registry: StdlibRegistry,
    pub grid: GridDimensions,
}

/// Checks a standalone handler program.
///
/// Returns `Ok` with the typed handler plus non-blocking warnings, or `Err` with
/// every collected error.
pub fn check_handler(
    program: &Program,
    config: &AnalysisConfig,
    current_player: Option<u32>,
) -> Result<(CheckedHandler, Vec<Diagnostic>), Vec<Diagnostic>> {
    let mut checker = Checker::new(&config.registry, &config.grid, current_player);

    let stmts: Vec<&Stmt> = program.statements.iter().collect();

    checker.push_scope();
    let (body, _) = checker.check_statement_sequence(&stmts);
    checker.pop_scope();

    let handler = CheckedHandler { body };
    let diagnostics = checker.diagnostics;
    split_diagnostics(diagnostics, |diagnostics| (handler, diagnostics))
}

/// Internal expression type that carries an error marker for cascade suppression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckedType {
    Known(Type),
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindingKind {
    Let,
    For,
}

struct Binding {
    ty: CheckedType,
    read: bool,
    kind: BindingKind,
    span: Span,
}

#[derive(Default)]
struct Scope {
    bindings: Vec<(String, Binding)>,
}

struct Checker<'a> {
    registry: &'a StdlibRegistry,
    grid: &'a GridDimensions,
    current_player: Option<u32>,
    scopes: Vec<Scope>,
    active_locals: usize,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn new(
        registry: &'a StdlibRegistry,
        grid: &'a GridDimensions,
        current_player: Option<u32>,
    ) -> Self {
        Self {
            registry,
            grid,
            current_player,
            scopes: Vec::new(),
            active_locals: 0,
            diagnostics: Vec::new(),
        }
    }

    fn push_error(&mut self, span: Span, kind: DiagnosticKind) {
        self.diagnostics.push(Diagnostic::error(span, kind));
    }

    fn push_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    fn pop_scope(&mut self) {
        let scope = self.scopes.pop().expect("scope stack must not underflow");
        self.active_locals -= scope.bindings.len();
        for (name, binding) in scope.bindings {
            if !binding.read {
                let kind = match binding.kind {
                    BindingKind::Let => DiagnosticKind::UnusedVariable { name },
                    BindingKind::For => DiagnosticKind::UnusedLoopVariable { name },
                };
                self.diagnostics
                    .push(Diagnostic::warning(binding.span, kind));
            }
        }
    }

    fn declare(&mut self, name: &str, ty: CheckedType, kind: BindingKind, span: Span) {
        self.active_locals += 1;
        if self.active_locals > MAX_LOCALS {
            self.push_error(span, DiagnosticKind::TooManyLocals { limit: MAX_LOCALS });
        }
        self.scopes
            .last_mut()
            .expect("declaration requires an active scope")
            .bindings
            .push((
                name.to_string(),
                Binding {
                    ty,
                    read: false,
                    kind,
                    span,
                },
            ));
    }

    fn find_local(&self, name: &str) -> Option<(CheckedType, BindingKind)> {
        for scope in self.scopes.iter().rev() {
            for (candidate, binding) in scope.bindings.iter().rev() {
                if candidate == name {
                    return Some((binding.ty, binding.kind));
                }
            }
        }
        None
    }

    fn read_local(&mut self, name: &str) -> Option<(CheckedType, BindingKind)> {
        for scope in self.scopes.iter_mut().rev() {
            for (candidate, binding) in scope.bindings.iter_mut().rev() {
                if candidate == name {
                    binding.read = true;
                    return Some((binding.ty, binding.kind));
                }
            }
        }
        None
    }

    fn symbol_role(&self, name: &str) -> Option<String> {
        if self.registry.global(name).is_some() {
            return Some("stdlib_global".to_string());
        }
        if self.registry.function(name).is_some() {
            return Some("function".to_string());
        }
        if self.registry.action(name).is_some() {
            return Some("action".to_string());
        }
        if self.registry.order_by_key(name).is_some() {
            return Some("order_by_key".to_string());
        }
        None
    }

    fn check_declaration_name(&mut self, name: &Spanned<String>) {
        let text = name.node.clone();
        if self.registry.contains_name(&text) {
            self.push_error(
                name.span,
                DiagnosticKind::NameConflictsWithStdlib { name: text },
            );
        } else if self.find_local(&text).is_some() {
            self.push_error(name.span, DiagnosticKind::DuplicateVariable { name: text });
        }
    }

    fn check_statement_sequence(&mut self, stmts: &[&Stmt]) -> (Vec<CheckedStmt>, bool) {
        let mut checked = Vec::new();
        let mut exited = false;
        let mut warned = false;
        for stmt in stmts {
            if exited && !warned {
                self.diagnostics.push(Diagnostic::warning(
                    stmt_span(stmt),
                    DiagnosticKind::UnreachableCode,
                ));
                warned = true;
            }
            let (stmt, stmt_exits) = self.check_stmt(stmt);
            checked.push(stmt);
            if stmt_exits {
                exited = true;
            }
        }
        (checked, exited)
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> (CheckedStmt, bool) {
        match stmt {
            Stmt::Let { name, value, span } => self.check_let(name, value, *span),
            Stmt::Set { name, value, span } => self.check_set(name, value, *span),
            Stmt::If(if_stmt) => self.check_if(if_stmt),
            Stmt::For(for_stmt) => self.check_for(for_stmt),
            Stmt::Decision(decision) => self.check_decision(decision),
        }
    }

    fn check_let(
        &mut self,
        name: &Spanned<String>,
        value: &Expr,
        span: Span,
    ) -> (CheckedStmt, bool) {
        self.check_declaration_name(name);
        let (value, value_ty) = self.check_expr(value);
        self.declare(&name.node, value_ty, BindingKind::Let, name.span);
        (
            CheckedStmt::Let {
                name: name.node.clone(),
                value,
                span,
            },
            false,
        )
    }

    fn check_set(
        &mut self,
        name: &Spanned<String>,
        value: &Expr,
        span: Span,
    ) -> (CheckedStmt, bool) {
        let target = self.find_local(&name.node);
        match target {
            Some((_, BindingKind::For)) => {
                self.push_error(
                    name.span,
                    DiagnosticKind::CannotAssignToLoopVariable {
                        name: name.node.clone(),
                    },
                );
            }
            Some((_, BindingKind::Let)) => {}
            None => {
                if self.registry.global(&name.node).is_some() {
                    self.push_error(
                        name.span,
                        DiagnosticKind::CannotAssignToStdlibGlobal {
                            name: name.node.clone(),
                        },
                    );
                } else if let Some(role) = self.symbol_role(&name.node) {
                    self.push_error(
                        name.span,
                        DiagnosticKind::SymbolUsedInWrongRole {
                            name: name.node.clone(),
                            actual_role: role,
                            expected_role: "variable".to_string(),
                        },
                    );
                } else {
                    self.push_error(
                        name.span,
                        DiagnosticKind::CannotAssignToUndeclaredVariable {
                            name: name.node.clone(),
                        },
                    );
                }
            }
        }

        let (value, value_ty) = self.check_expr(value);
        if let Some((target_ty, BindingKind::Let)) = target {
            if let (CheckedType::Known(expected), CheckedType::Known(found)) = (target_ty, value_ty)
            {
                if expected != found {
                    self.push_error(
                        value.span,
                        DiagnosticKind::SetTypeMismatch {
                            name: name.node.clone(),
                            expected,
                            found,
                        },
                    );
                }
            }
        }

        (
            CheckedStmt::Set {
                name: name.node.clone(),
                value,
                span,
            },
            false,
        )
    }

    fn check_if(&mut self, if_stmt: &IfStmt) -> (CheckedStmt, bool) {
        let (if_branch, if_exits) = self.check_branch(&if_stmt.if_branch);
        let mut else_if_branches = Vec::new();
        let mut all_else_if_exit = true;
        for branch in &if_stmt.else_if_branches {
            let (checked, exits) = self.check_branch(branch);
            else_if_branches.push(checked);
            all_else_if_exit = all_else_if_exit && exits;
        }

        let has_else = !if_stmt.else_body.is_empty();
        let (else_body, else_exits) = if has_else {
            self.push_scope();
            let (body, exits) =
                self.check_statement_sequence(&if_stmt.else_body.iter().collect::<Vec<_>>());
            self.pop_scope();
            (body, exits)
        } else {
            (Vec::new(), false)
        };

        let exits = has_else && if_exits && all_else_if_exit && else_exits;
        (
            CheckedStmt::If(CheckedIfStmt {
                if_branch,
                else_if_branches,
                else_body,
                span: if_stmt.span,
            }),
            exits,
        )
    }

    fn check_branch(&mut self, branch: &IfBranch) -> (CheckedIfBranch, bool) {
        let (condition, condition_ty) = self.check_expr(&branch.condition);
        if let CheckedType::Known(ty) = condition_ty {
            if ty != Type::Boolean {
                self.push_error(
                    branch.condition.span,
                    DiagnosticKind::NonBooleanCondition { found: ty },
                );
            }
        }
        self.push_scope();
        let (body, exits) = self.check_statement_sequence(&branch.body.iter().collect::<Vec<_>>());
        self.pop_scope();
        (
            CheckedIfBranch {
                condition,
                body,
                span: branch.span,
            },
            exits,
        )
    }

    fn check_for(&mut self, for_stmt: &ForStmt) -> (CheckedStmt, bool) {
        self.check_declaration_name(&for_stmt.var);
        let (source, source_ty) = self.check_expr(&for_stmt.source);
        if let CheckedType::Known(ty) = source_ty {
            if ty != Type::PlayerList {
                self.push_error(
                    for_stmt.source.span,
                    DiagnosticKind::ForSourceMustBePlayerList { found: ty },
                );
            }
        }

        let order_by = for_stmt
            .order_by
            .as_ref()
            .map(|order_by| self.check_order_by(order_by));

        self.push_scope();
        self.declare(
            &for_stmt.var.node,
            CheckedType::Known(Type::Player),
            BindingKind::For,
            for_stmt.var.span,
        );

        let where_clause = for_stmt
            .where_clause
            .as_ref()
            .map(|where_clause| self.check_where(where_clause));

        let (body, _) = self.check_statement_sequence(&for_stmt.body.iter().collect::<Vec<_>>());
        self.pop_scope();

        (
            CheckedStmt::For(CheckedForStmt {
                var: for_stmt.var.node.clone(),
                source,
                order_by,
                where_clause,
                body,
                span: for_stmt.span,
            }),
            false,
        )
    }

    fn check_where(&mut self, where_clause: &Expr) -> CheckedExpr {
        let (expr, ty) = self.check_expr(where_clause);
        if let CheckedType::Known(ty) = ty {
            if ty != Type::Boolean {
                self.push_error(
                    where_clause.span,
                    DiagnosticKind::NonBooleanCondition { found: ty },
                );
            }
        }
        expr
    }

    fn check_order_by(&mut self, order_by: &OrderBy) -> CheckedOrderBy {
        let key = order_by.key.node.clone();
        let lua_iterator = match self.registry.order_by_key(&key) {
            Some(symbol) => match order_by.direction {
                SortDirection::Asc => symbol.lua_iterator_asc.clone(),
                SortDirection::Desc => symbol.lua_iterator_desc.clone(),
            },
            None => {
                if let Some(role) = self.symbol_role(&key) {
                    self.push_error(
                        order_by.key.span,
                        DiagnosticKind::SymbolUsedInWrongRole {
                            name: key.clone(),
                            actual_role: role,
                            expected_role: "order_by_key".to_string(),
                        },
                    );
                } else {
                    self.push_error(
                        order_by.key.span,
                        DiagnosticKind::UnknownOrderByKey { name: key.clone() },
                    );
                }
                String::new()
            }
        };
        CheckedOrderBy {
            key,
            direction: order_by.direction,
            lua_iterator,
        }
    }

    fn check_decision(&mut self, decision: &DecisionStmt) -> (CheckedStmt, bool) {
        let name = decision.action.node.clone();
        let action = self.registry.action(&name).cloned();
        let Some(action) = action else {
            if let Some(role) = self.symbol_role(&name) {
                self.push_error(
                    decision.action.span,
                    DiagnosticKind::SymbolUsedInWrongRole {
                        name,
                        actual_role: role,
                        expected_role: "action".to_string(),
                    },
                );
            } else {
                self.push_error(decision.action.span, DiagnosticKind::UnknownAction { name });
            }
            return (
                CheckedStmt::Decision(CheckedDecisionStmt {
                    lua_fn: String::new(),
                    arg: None,
                    reason: None,
                    span: decision.span,
                }),
                true,
            );
        };

        let expected = match action.arg {
            ActionArg::None => 0,
            ActionArg::One(_) => 1,
        };
        let found = if decision.arg.is_some() { 1 } else { 0 };
        if expected != found {
            self.push_error(
                decision.action.span,
                DiagnosticKind::DecisionArityMismatch {
                    action: name.clone(),
                    expected,
                    found,
                },
            );
        }

        let arg = decision.arg.as_ref().map(|arg| {
            let (expr, ty) = self.check_expr(arg);
            if let ActionArg::One(allowed) = &action.arg {
                if let CheckedType::Known(found) = ty {
                    if !allowed.contains(&found) {
                        self.push_error(
                            arg.span,
                            DiagnosticKind::DecisionArgumentTypeMismatch {
                                action: name.clone(),
                                expected: allowed.clone(),
                                found,
                            },
                        );
                    }
                }
            }
            expr
        });

        let reason = decision.reason.as_ref().map(|reason| {
            let (expr, ty) = self.check_expr(reason);
            if let CheckedType::Known(found) = ty {
                if found != Type::String {
                    self.push_error(reason.span, DiagnosticKind::BecauseMustBeString { found });
                }
            }
            expr
        });

        (
            CheckedStmt::Decision(CheckedDecisionStmt {
                lua_fn: action.lua_fn,
                arg,
                reason,
                span: decision.span,
            }),
            true,
        )
    }

    fn check_expr(&mut self, expr: &Expr) -> (CheckedExpr, CheckedType) {
        match &expr.kind {
            ExprKind::Number(value) => (
                CheckedExpr {
                    kind: CheckedExprKind::Number(*value),
                    ty: Type::Number,
                    span: expr.span,
                },
                CheckedType::Known(Type::Number),
            ),
            ExprKind::String(value) => (
                CheckedExpr {
                    kind: CheckedExprKind::String(value.clone()),
                    ty: Type::String,
                    span: expr.span,
                },
                CheckedType::Known(Type::String),
            ),
            ExprKind::Bool(value) => (
                CheckedExpr {
                    kind: CheckedExprKind::Bool(*value),
                    ty: Type::Boolean,
                    span: expr.span,
                },
                CheckedType::Known(Type::Boolean),
            ),
            ExprKind::Domain(lit) => self.check_domain_expr(lit, expr.span),
            ExprKind::Ident(name) => self.check_ident(name, expr.span),
            ExprKind::Call(call) => self.check_call(call),
            ExprKind::Unary { op, operand } => self.check_unary(*op, operand, expr.span),
            ExprKind::Binary { op, left, right } => self.check_binary(*op, left, right, expr.span),
        }
    }

    fn check_domain_expr(&mut self, lit: &DomainLit, span: Span) -> (CheckedExpr, CheckedType) {
        let natural = domain_type(lit);
        let checked = check_domain_lit(lit, self.grid, self.current_player, &mut self.diagnostics);
        let concrete = concrete_type(checked, natural);
        (
            CheckedExpr {
                kind: CheckedExprKind::Domain(lit.clone()),
                ty: concrete,
                span,
            },
            checked,
        )
    }

    fn check_ident(&mut self, name: &str, span: Span) -> (CheckedExpr, CheckedType) {
        if let Some((ty, _)) = self.read_local(name) {
            return (
                CheckedExpr {
                    kind: CheckedExprKind::LocalVar(name.to_string()),
                    ty: concrete_type(ty, Type::Boolean),
                    span,
                },
                ty,
            );
        }
        if let Some(global) = self.registry.global(name) {
            let ty = global.ty;
            let lua_fn = global.lua_fn.clone();
            return (
                CheckedExpr {
                    kind: CheckedExprKind::StdlibGlobal {
                        name: name.to_string(),
                        lua_fn,
                    },
                    ty,
                    span,
                },
                CheckedType::Known(ty),
            );
        }
        if let Some(role) = self.symbol_role(name) {
            self.push_error(
                span,
                DiagnosticKind::SymbolUsedInWrongRole {
                    name: name.to_string(),
                    actual_role: role,
                    expected_role: "value".to_string(),
                },
            );
        } else {
            self.push_error(
                span,
                DiagnosticKind::UnknownIdentifier {
                    name: name.to_string(),
                },
            );
        }
        (
            CheckedExpr {
                kind: CheckedExprKind::LocalVar(name.to_string()),
                ty: Type::Boolean,
                span,
            },
            CheckedType::Error,
        )
    }

    fn check_call(&mut self, call: &CallExpr) -> (CheckedExpr, CheckedType) {
        let name = call.name.node.clone();
        if self.registry.global(&name).is_some() {
            self.push_error(call.name.span, DiagnosticKind::CallOnStdlibGlobal { name });
            return (error_expr(call.span), CheckedType::Error);
        }

        let Some(function) = self.registry.function(&name).cloned() else {
            if let Some(role) = self.symbol_role(&name) {
                self.push_error(
                    call.name.span,
                    DiagnosticKind::SymbolUsedInWrongRole {
                        name,
                        actual_role: role,
                        expected_role: "function".to_string(),
                    },
                );
            } else {
                self.push_error(call.name.span, DiagnosticKind::UnknownFunction { name });
            }
            return (error_expr(call.span), CheckedType::Error);
        };

        let mut has_error = false;
        let mut provided: Vec<(String, CheckedExpr, CheckedType)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        for arg in &call.args {
            let param = arg.name.node.clone();
            let (value, value_ty) = self.check_expr(&arg.value);
            if value_ty == CheckedType::Error {
                has_error = true;
            }
            if !function.params.iter().any(|spec| spec.name == param) {
                self.push_error(
                    arg.name.span,
                    DiagnosticKind::UnknownArgumentName {
                        function: name.clone(),
                        param,
                    },
                );
                has_error = true;
                continue;
            }
            if !seen.insert(param.clone()) {
                self.push_error(
                    arg.name.span,
                    DiagnosticKind::DuplicateCallArgument {
                        function: name.clone(),
                        param,
                    },
                );
                has_error = true;
                continue;
            }
            provided.push((param, value, value_ty));
        }

        let mut ordered_args = Vec::new();
        for spec in &function.params {
            match provided.iter().find(|(param, _, _)| param == &spec.name) {
                Some((_, value, value_ty)) => {
                    if let CheckedType::Known(found) = value_ty {
                        if !spec.types.contains(found) {
                            self.push_error(
                                value.span,
                                DiagnosticKind::ArgumentTypeMismatch {
                                    function: name.clone(),
                                    param: spec.name.clone(),
                                    expected: spec.types.clone(),
                                    found: *found,
                                },
                            );
                            has_error = true;
                        }
                    }
                    ordered_args.push(value.clone());
                }
                None => {
                    self.push_error(
                        call.name.span,
                        DiagnosticKind::MissingCallArgument {
                            function: name.clone(),
                            param: spec.name.clone(),
                        },
                    );
                    has_error = true;
                }
            }
        }

        let result_ty = if has_error {
            CheckedType::Error
        } else {
            CheckedType::Known(function.return_type)
        };
        (
            CheckedExpr {
                kind: CheckedExprKind::Call {
                    name,
                    lua_fn: function.lua_fn,
                    args: ordered_args,
                },
                ty: concrete_type(result_ty, function.return_type),
                span: call.span,
            },
            result_ty,
        )
    }

    fn check_unary(
        &mut self,
        op: UnaryOp,
        operand: &Expr,
        span: Span,
    ) -> (CheckedExpr, CheckedType) {
        let (operand, operand_ty) = self.check_expr(operand);
        let result_ty = match operand_ty {
            CheckedType::Error => CheckedType::Error,
            CheckedType::Known(ty) => {
                let expected = match op {
                    UnaryOp::Neg => Type::Number,
                    UnaryOp::Not => Type::Boolean,
                };
                if ty != expected {
                    self.push_error(
                        span,
                        DiagnosticKind::UnaryOperatorTypeMismatch { op, operand: ty },
                    );
                    CheckedType::Error
                } else {
                    CheckedType::Known(ty)
                }
            }
        };
        let fallback = match op {
            UnaryOp::Neg => Type::Number,
            UnaryOp::Not => Type::Boolean,
        };
        (
            CheckedExpr {
                kind: CheckedExprKind::Unary {
                    op,
                    operand: Box::new(operand),
                },
                ty: concrete_type(result_ty, fallback),
                span,
            },
            result_ty,
        )
    }

    fn check_binary(
        &mut self,
        op: BinOp,
        left: &Expr,
        right: &Expr,
        span: Span,
    ) -> (CheckedExpr, CheckedType) {
        let (left, left_ty) = self.check_expr(left);
        let (right, right_ty) = self.check_expr(right);
        let result_ty = match (left_ty, right_ty) {
            (CheckedType::Error, _) | (_, CheckedType::Error) => CheckedType::Error,
            (CheckedType::Known(l), CheckedType::Known(r)) => {
                self.check_binary_rule(op, l, r, span)
            }
        };
        let fallback = binary_result_type(op);
        (
            CheckedExpr {
                kind: CheckedExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                ty: concrete_type(result_ty, fallback),
                span,
            },
            result_ty,
        )
    }

    fn check_binary_rule(&mut self, op: BinOp, left: Type, right: Type, span: Span) -> CheckedType {
        match op {
            BinOp::Or | BinOp::And => {
                if left == Type::Boolean && right == Type::Boolean {
                    CheckedType::Known(Type::Boolean)
                } else {
                    self.push_error(
                        span,
                        DiagnosticKind::BinaryOperatorTypeMismatch { op, left, right },
                    );
                    CheckedType::Error
                }
            }
            BinOp::Eq | BinOp::NotEq => {
                if left == right {
                    CheckedType::Known(Type::Boolean)
                } else {
                    self.push_error(span, DiagnosticKind::EqualityTypeMismatch { left, right });
                    CheckedType::Error
                }
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if left == Type::Number && right == Type::Number {
                    CheckedType::Known(Type::Boolean)
                } else {
                    self.push_error(
                        span,
                        DiagnosticKind::BinaryOperatorTypeMismatch { op, left, right },
                    );
                    CheckedType::Error
                }
            }
            BinOp::In => {
                if (left == Type::Player || left == Type::Position) && right == Type::Area {
                    CheckedType::Known(Type::Boolean)
                } else {
                    self.push_error(span, DiagnosticKind::InOperatorTypeMismatch { left, right });
                    CheckedType::Error
                }
            }
            BinOp::Add => {
                if left == Type::Number && right == Type::Number {
                    CheckedType::Known(Type::Number)
                } else if left == Type::String && right == Type::String {
                    CheckedType::Known(Type::String)
                } else {
                    self.push_error(
                        span,
                        DiagnosticKind::BinaryOperatorTypeMismatch { op, left, right },
                    );
                    CheckedType::Error
                }
            }
            BinOp::Sub | BinOp::Mul => {
                if left == Type::Number && right == Type::Number {
                    CheckedType::Known(Type::Number)
                } else {
                    self.push_error(
                        span,
                        DiagnosticKind::BinaryOperatorTypeMismatch { op, left, right },
                    );
                    CheckedType::Error
                }
            }
        }
    }
}

fn split_diagnostics<T>(
    diagnostics: Vec<Diagnostic>,
    ok: impl FnOnce(Vec<Diagnostic>) -> (T, Vec<Diagnostic>),
) -> Result<(T, Vec<Diagnostic>), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    for diagnostic in diagnostics {
        match diagnostic.severity {
            crate::diagnostics::Severity::Error => errors.push(diagnostic),
            crate::diagnostics::Severity::Warning => warnings.push(diagnostic),
        }
    }
    if errors.is_empty() {
        Ok(ok(warnings))
    } else {
        Err(errors)
    }
}

fn concrete_type(ty: CheckedType, fallback: Type) -> Type {
    match ty {
        CheckedType::Known(ty) => ty,
        CheckedType::Error => fallback,
    }
}

fn error_expr(span: Span) -> CheckedExpr {
    CheckedExpr {
        kind: CheckedExprKind::Bool(false),
        ty: Type::Boolean,
        span,
    }
}

fn domain_type(lit: &DomainLit) -> Type {
    match lit {
        DomainLit::Player { .. } => Type::Player,
        DomainLit::Region { .. } => Type::Area,
        DomainLit::PlayerList(_) => Type::PlayerList,
    }
}

fn check_domain_lit(
    lit: &DomainLit,
    grid: &GridDimensions,
    current_player: Option<u32>,
    diagnostics: &mut Vec<Diagnostic>,
) -> CheckedType {
    match lit {
        DomainLit::Player { number, span, .. } => {
            if (1..=11).contains(number) {
                CheckedType::Known(Type::Player)
            } else {
                diagnostics.push(Diagnostic::error(
                    *span,
                    DiagnosticKind::PlayerNumberOutOfRange { number: *number },
                ));
                CheckedType::Error
            }
        }
        DomainLit::Region { from, to, span } => {
            let mut valid = true;
            let out_of_bounds = |cell: &crate::ast::GridCell| {
                cell.col < 1 || cell.col > grid.columns || cell.row < 1 || cell.row > grid.rows
            };
            if out_of_bounds(from) {
                diagnostics.push(Diagnostic::error(
                    *span,
                    DiagnosticKind::RegionOutOfBounds {
                        cell: from.raw.clone(),
                    },
                ));
                valid = false;
            }
            if from != to && out_of_bounds(to) {
                diagnostics.push(Diagnostic::error(
                    *span,
                    DiagnosticKind::RegionOutOfBounds {
                        cell: to.raw.clone(),
                    },
                ));
                valid = false;
            }
            if from.col > to.col || from.row > to.row {
                diagnostics.push(Diagnostic::error(*span, DiagnosticKind::InvertedRegion));
                valid = false;
            }
            if valid {
                CheckedType::Known(Type::Area)
            } else {
                CheckedType::Error
            }
        }
        DomainLit::PlayerList(list) => {
            let mut valid = true;
            if let PlayerList::Explicit(numbers) = &list.players {
                for number in numbers {
                    if !(1..=11).contains(number) {
                        diagnostics.push(Diagnostic::error(
                            list.span,
                            DiagnosticKind::PlayerNumberOutOfRange { number: *number },
                        ));
                        valid = false;
                    }
                }
                if let Some(me) = current_player {
                    if list.side == PlayerSide::Teammate && numbers.contains(&me) {
                        diagnostics.push(Diagnostic::warning(
                            list.span,
                            DiagnosticKind::SelfInTeammatesList { number: me },
                        ));
                    }
                }
            }
            if valid {
                CheckedType::Known(Type::PlayerList)
            } else {
                CheckedType::Error
            }
        }
    }
}

fn stmt_span(stmt: &Stmt) -> Span {
    match stmt {
        Stmt::Let { span, .. } | Stmt::Set { span, .. } => *span,
        Stmt::If(if_stmt) => if_stmt.span,
        Stmt::For(for_stmt) => for_stmt.span,
        Stmt::Decision(decision) => decision.span,
    }
}

fn binary_result_type(op: BinOp) -> Type {
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul => Type::Number,
        BinOp::Or
        | BinOp::And
        | BinOp::Eq
        | BinOp::NotEq
        | BinOp::Lt
        | BinOp::Le
        | BinOp::Gt
        | BinOp::Ge
        | BinOp::In => Type::Boolean,
    }
}
