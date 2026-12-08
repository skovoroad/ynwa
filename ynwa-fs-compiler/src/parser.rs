use crate::ast::*;
use crate::diagnostics::{Diagnostic, DiagnosticKind, Position, Span};
use crate::lexer::{tokenize, Token, TokenKind};

const MAX_NESTING_DEPTH: usize = 64;

const PREC_OR: u8 = 1;
const PREC_AND: u8 = 2;
const PREC_NOT: u8 = 3;
const PREC_CMP: u8 = 4;
const PREC_ADD: u8 = 5;
const PREC_MUL: u8 = 6;
const PREC_UNARY: u8 = 7;

/// Parses FootballScript source into a spanned AST, failing fast on the first error.
pub fn parse(src: &str) -> Result<Program, Diagnostic> {
    let tokens = tokenize(src)?;
    Parser::new(tokens).parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    last_end: Position,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            depth: 0,
            last_end: Position::new(0, 1, 1),
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    fn peek_nth_kind(&self, n: usize) -> &TokenKind {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)].kind
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        self.last_end = token.span.end;
        token
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.peek_kind() == kind
    }

    fn at_keyword(&self, name: &str) -> bool {
        self.peek_kind().keyword_name() == Some(name)
    }

    fn at_any_keyword(&self, names: &[&str]) -> bool {
        names.iter().any(|name| self.at_keyword(name))
    }

    fn enter(&mut self) -> Result<(), Diagnostic> {
        self.depth += 1;
        if self.depth > MAX_NESTING_DEPTH {
            return Err(Diagnostic::error(
                self.peek().span,
                DiagnosticKind::NestingTooDeep {
                    max_depth: MAX_NESTING_DEPTH,
                },
            ));
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.depth -= 1;
    }

    fn expect(&mut self, kind: &TokenKind, expected: &str) -> Result<Token, Diagnostic> {
        if self.peek_kind() == kind {
            Ok(self.advance())
        } else {
            Err(Diagnostic::error(
                self.peek().span,
                DiagnosticKind::ExpectedToken {
                    expected: expected.to_string(),
                    found: self.peek().kind.to_string(),
                },
            ))
        }
    }

    fn expect_assign(&mut self) -> Result<Token, Diagnostic> {
        self.expect(&TokenKind::Assign, "`=`")
    }

    fn expect_keyword(&mut self, name: &str) -> Result<Token, Diagnostic> {
        if self.at_keyword(name) {
            Ok(self.advance())
        } else {
            Err(Diagnostic::error(
                self.peek().span,
                DiagnosticKind::ExpectedToken {
                    expected: format!("`{name}`"),
                    found: self.peek().kind.to_string(),
                },
            ))
        }
    }

    fn expect_end_keyword(&mut self, expected: &str) -> Result<Token, Diagnostic> {
        if self.at_keyword(expected) {
            return Ok(self.advance());
        }
        let found = match self.peek().kind.keyword_name() {
            Some(name) => name.to_string(),
            None => self.peek().kind.to_string(),
        };
        Err(Diagnostic::error(
            self.peek().span,
            DiagnosticKind::MismatchedEndKeyword {
                expected: expected.to_string(),
                found,
            },
        ))
    }

    fn parse_program(mut self) -> Result<Program, Diagnostic> {
        let mut items = Vec::new();
        while !self.at(&TokenKind::Eof) {
            if self.at_keyword("block") {
                items.push(TopLevelItem::Block(self.parse_block()?));
            } else {
                items.push(TopLevelItem::Stmt(Box::new(self.parse_stmt()?)));
            }
        }
        Ok(Program { items })
    }

    fn parse_block(&mut self) -> Result<BlockDecl, Diagnostic> {
        let start = self.expect_keyword("block")?.span.start;
        let name = self.parse_ident_name()?;
        let body = self.parse_stmt_list(&["end"])?;
        self.expect_keyword("end")?;
        let end = self.expect_end_keyword("block")?.span.end;
        Ok(BlockDecl {
            name,
            body,
            span: Span::new(start, end),
        })
    }

    fn parse_stmt_list(&mut self, terminators: &[&str]) -> Result<Vec<Stmt>, Diagnostic> {
        let mut stmts = Vec::new();
        while !self.at(&TokenKind::Eof) && !self.at_any_keyword(terminators) {
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        match self.peek_kind() {
            TokenKind::Let | TokenKind::Set => self.parse_let_or_set(),
            TokenKind::If => self.parse_if(),
            TokenKind::For => self.parse_for(),
            TokenKind::Use => self.parse_use(),
            TokenKind::Decision => self.parse_decision(),
            TokenKind::Block => Err(Diagnostic::error(
                self.peek().span,
                DiagnosticKind::BlockNotAllowedHere,
            )),
            _ => Err(Diagnostic::error(
                self.peek().span,
                DiagnosticKind::UnexpectedToken {
                    expected: "statement".to_string(),
                    found: self.peek().kind.to_string(),
                },
            )),
        }
    }

    fn parse_let_or_set(&mut self) -> Result<Stmt, Diagnostic> {
        let keyword = self.advance();
        let name = self.parse_ident_name()?;
        self.expect_assign()?;
        let value = self.parse_expr()?;
        let span = Span::new(keyword.span.start, value.span.end);
        match keyword.kind {
            TokenKind::Let => Ok(Stmt::Let { name, value, span }),
            TokenKind::Set => Ok(Stmt::Set { name, value, span }),
            _ => unreachable!(),
        }
    }

    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        self.enter()?;
        let start = self.expect_keyword("if")?.span.start;
        let condition = self.parse_expr()?;
        self.expect_keyword("then")?;
        let if_body = self.parse_stmt_list(&["else", "end"])?;
        let if_branch = IfBranch {
            condition,
            body: if_body,
            span: Span::new(start, self.last_end),
        };

        let mut else_if_branches = Vec::new();
        let mut else_body = Vec::new();
        while self.at_keyword("else") {
            let else_start = self.advance().span.start;
            if self.at_keyword("if") {
                self.advance();
                let condition = self.parse_expr()?;
                self.expect_keyword("then")?;
                let body = self.parse_stmt_list(&["else", "end"])?;
                else_if_branches.push(IfBranch {
                    condition,
                    body,
                    span: Span::new(else_start, self.last_end),
                });
            } else {
                else_body = self.parse_stmt_list(&["end"])?;
                break;
            }
        }

        self.expect_keyword("end")?;
        let end = self.expect_end_keyword("if")?.span.end;
        self.exit();
        Ok(Stmt::If(IfStmt {
            if_branch,
            else_if_branches,
            else_body,
            span: Span::new(start, end),
        }))
    }

    fn parse_for(&mut self) -> Result<Stmt, Diagnostic> {
        self.enter()?;
        let start = self.expect_keyword("for")?.span.start;
        let var = self.parse_ident_name()?;
        self.expect_keyword("in")?;
        let source = self.parse_expr()?;

        let mut order_by = None;
        let mut where_clause = None;
        loop {
            if self.at_keyword("order") {
                if order_by.is_some() {
                    return Err(Diagnostic::error(
                        self.peek().span,
                        DiagnosticKind::DuplicateForClause {
                            clause: "order by".to_string(),
                        },
                    ));
                }
                order_by = Some(self.parse_order_by()?);
            } else if self.at_keyword("where") {
                if where_clause.is_some() {
                    return Err(Diagnostic::error(
                        self.peek().span,
                        DiagnosticKind::DuplicateForClause {
                            clause: "where".to_string(),
                        },
                    ));
                }
                where_clause = Some(self.parse_where()?);
            } else {
                break;
            }
        }

        self.expect_keyword("do")?;
        let body = self.parse_stmt_list(&["end"])?;
        self.expect_keyword("end")?;
        let end = self.expect_end_keyword("for")?.span.end;
        self.exit();
        Ok(Stmt::For(ForStmt {
            var,
            source,
            order_by,
            where_clause,
            body,
            span: Span::new(start, end),
        }))
    }

    fn parse_order_by(&mut self) -> Result<OrderBy, Diagnostic> {
        let start = self.expect_keyword("order")?.span.start;
        self.expect_keyword("by")?;
        let key = self.parse_ident_name()?;
        let direction = if self.at_keyword("asc") {
            self.advance();
            SortDirection::Asc
        } else if self.at_keyword("desc") {
            self.advance();
            SortDirection::Desc
        } else {
            SortDirection::Asc
        };
        let span = Span::new(start, self.last_end);
        Ok(OrderBy {
            key,
            direction,
            span,
        })
    }

    fn parse_where(&mut self) -> Result<Expr, Diagnostic> {
        self.expect_keyword("where")?;
        self.parse_expr()
    }

    fn parse_use(&mut self) -> Result<Stmt, Diagnostic> {
        let keyword = self.expect_keyword("use")?;
        let name = self.parse_ident_name()?;
        let span = Span::new(keyword.span.start, name.span.end);
        Ok(Stmt::Use { name, span })
    }

    fn parse_decision(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect_keyword("decision")?.span.start;
        self.expect(&TokenKind::Colon, "`:`")?;
        let action = self.parse_ident_name()?;
        let arg = if self.at_decision_arg_boundary() {
            None
        } else {
            Some(self.parse_expr()?)
        };
        let reason = if self.at_keyword("because") {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };
        let span = Span::new(start, self.last_end);
        Ok(Stmt::Decision(DecisionStmt {
            action,
            arg,
            reason,
            span,
        }))
    }

    fn at_decision_arg_boundary(&self) -> bool {
        matches!(
            self.peek_kind(),
            TokenKind::Because
                | TokenKind::Let
                | TokenKind::Set
                | TokenKind::If
                | TokenKind::Else
                | TokenKind::End
                | TokenKind::For
                | TokenKind::Use
                | TokenKind::Decision
                | TokenKind::Block
                | TokenKind::Eof
        )
    }

    fn parse_ident_name(&mut self) -> Result<Spanned<String>, Diagnostic> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::Ident(name) => {
                self.advance();
                Ok(Spanned::new(name.clone(), token.span))
            }
            _ => Err(Diagnostic::error(
                token.span,
                DiagnosticKind::ExpectedToken {
                    expected: "identifier".to_string(),
                    found: token.kind.to_string(),
                },
            )),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_expr_bp(0)
    }

    fn parse_expr_bp(&mut self, min_bp: u8) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_prefix()?;
        while let Some((op, lbp, rbp)) = self.infix_bp() {
            if lbp < min_bp {
                break;
            }
            self.advance();
            let right = self.parse_expr_bp(rbp)?;
            let span = Span::new(left.span.start, right.span.end);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
            if is_comparison(op) && self.infix_is_comparison() {
                return Err(Diagnostic::error(
                    self.peek().span,
                    DiagnosticKind::ChainedComparisonNotAllowed,
                ));
            }
        }
        Ok(left)
    }

    fn infix_bp(&self) -> Option<(BinOp, u8, u8)> {
        let (op, prec) = match self.peek_kind() {
            TokenKind::Or => (BinOp::Or, PREC_OR),
            TokenKind::And => (BinOp::And, PREC_AND),
            TokenKind::Eq => (BinOp::Eq, PREC_CMP),
            TokenKind::NotEq => (BinOp::NotEq, PREC_CMP),
            TokenKind::Lt => (BinOp::Lt, PREC_CMP),
            TokenKind::Le => (BinOp::Le, PREC_CMP),
            TokenKind::Gt => (BinOp::Gt, PREC_CMP),
            TokenKind::Ge => (BinOp::Ge, PREC_CMP),
            TokenKind::In => (BinOp::In, PREC_CMP),
            TokenKind::Plus => (BinOp::Add, PREC_ADD),
            TokenKind::Minus => (BinOp::Sub, PREC_ADD),
            TokenKind::Star => (BinOp::Mul, PREC_MUL),
            _ => return None,
        };
        Some((op, prec, prec + 1))
    }

    fn infix_is_comparison(&self) -> bool {
        matches!(
            self.peek_kind(),
            TokenKind::Eq
                | TokenKind::NotEq
                | TokenKind::Lt
                | TokenKind::Le
                | TokenKind::Gt
                | TokenKind::Ge
                | TokenKind::In
        )
    }

    fn parse_prefix(&mut self) -> Result<Expr, Diagnostic> {
        match self.peek_kind() {
            TokenKind::Minus => {
                self.enter()?;
                let token = self.advance();
                let operand = self.parse_expr_bp(PREC_UNARY)?;
                self.exit();
                let span = Span::new(token.span.start, operand.span.end);
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Neg,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }
            TokenKind::Not => {
                self.enter()?;
                let token = self.advance();
                let operand = self.parse_expr_bp(PREC_NOT)?;
                self.exit();
                let span = Span::new(token.span.start, operand.span.end);
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::IntLit(value) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Number(value.parse::<f64>().unwrap()),
                    span: token.span,
                })
            }
            TokenKind::FloatLit(value) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Number(value.parse::<f64>().unwrap()),
                    span: token.span,
                })
            }
            TokenKind::StringLit(value) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::String(value.clone()),
                    span: token.span,
                })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Bool(true),
                    span: token.span,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Bool(false),
                    span: token.span,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if self.at(&TokenKind::LParen) {
                    self.parse_call(Spanned::new(name.clone(), token.span))
                } else {
                    Ok(Expr {
                        kind: ExprKind::Ident(name.clone()),
                        span: token.span,
                    })
                }
            }
            TokenKind::Teammate
            | TokenKind::Opponent
            | TokenKind::Teammates
            | TokenKind::Opponents
            | TokenKind::Region => self.parse_domain_lit(),
            TokenKind::LParen => self.parse_parenthesized(),
            _ => Err(Diagnostic::error(
                token.span,
                DiagnosticKind::UnexpectedToken {
                    expected: "expression".to_string(),
                    found: token.kind.to_string(),
                },
            )),
        }
    }

    fn parse_parenthesized(&mut self) -> Result<Expr, Diagnostic> {
        let start = self.expect(&TokenKind::LParen, "`(`")?.span.start;
        self.enter()?;
        let inner = self.parse_expr()?;
        self.exit();
        let end = self.expect(&TokenKind::RParen, "`)`")?.span.end;
        Ok(Expr {
            kind: inner.kind,
            span: Span::new(start, end),
        })
    }

    fn parse_call(&mut self, name: Spanned<String>) -> Result<Expr, Diagnostic> {
        self.expect(&TokenKind::LParen, "`(`")?;
        self.enter()?;
        let args = self.parse_call_args()?;
        self.exit();
        let end = self.expect(&TokenKind::RParen, "`)`")?.span.end;
        let span = Span::new(name.span.start, end);
        Ok(Expr {
            kind: ExprKind::Call(CallExpr { name, args, span }),
            span,
        })
    }

    fn parse_call_args(&mut self) -> Result<Vec<NamedArg>, Diagnostic> {
        let mut args = Vec::new();
        if self.at(&TokenKind::RParen) {
            return Ok(args);
        }
        loop {
            let is_named = matches!(self.peek_kind(), TokenKind::Ident(_))
                && matches!(self.peek_nth_kind(1), TokenKind::Assign);
            if !is_named {
                return Err(Diagnostic::error(
                    self.peek().span,
                    DiagnosticKind::PositionalArgumentNotAllowed,
                ));
            }
            args.push(self.parse_named_arg()?);
            if !self.at(&TokenKind::Comma) {
                break;
            }
            self.advance();
            if self.at(&TokenKind::RParen) {
                return Err(Diagnostic::error(
                    self.peek().span,
                    DiagnosticKind::ExpectedToken {
                        expected: "named argument".to_string(),
                        found: self.peek().kind.to_string(),
                    },
                ));
            }
        }
        Ok(args)
    }

    fn parse_named_arg(&mut self) -> Result<NamedArg, Diagnostic> {
        let name = self.parse_ident_name()?;
        self.expect_assign()?;
        let value = self.parse_expr()?;
        let span = Span::new(name.span.start, value.span.end);
        Ok(NamedArg { name, value, span })
    }

    fn parse_domain_lit(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.advance();
        match token.kind {
            TokenKind::Teammate | TokenKind::Opponent => {
                let side = if token.kind == TokenKind::Teammate {
                    PlayerSide::Teammate
                } else {
                    PlayerSide::Opponent
                };
                let number = self.expect_int_literal()?;
                let span = Span::new(token.span.start, self.last_end);
                Ok(Expr {
                    kind: ExprKind::Domain(DomainLit::Player { side, number, span }),
                    span,
                })
            }
            TokenKind::Region => {
                let from = self.parse_grid_cell()?;
                let to = if self.at(&TokenKind::Colon) {
                    self.advance();
                    self.parse_grid_cell()?
                } else {
                    from.clone()
                };
                let span = Span::new(token.span.start, self.last_end);
                Ok(Expr {
                    kind: ExprKind::Domain(DomainLit::Region { from, to, span }),
                    span,
                })
            }
            TokenKind::Teammates | TokenKind::Opponents => {
                let side = if token.kind == TokenKind::Teammates {
                    PlayerSide::Teammate
                } else {
                    PlayerSide::Opponent
                };
                let players = self.parse_player_list()?;
                let span = Span::new(token.span.start, self.last_end);
                Ok(Expr {
                    kind: ExprKind::Domain(DomainLit::PlayerList(PlayerListLit {
                        side,
                        players,
                        span,
                    })),
                    span,
                })
            }
            _ => unreachable!(),
        }
    }

    fn parse_player_list(&mut self) -> Result<PlayerList, Diagnostic> {
        self.expect(&TokenKind::LBracket, "`[`")?;
        if self.at(&TokenKind::Ellipsis) {
            self.advance();
            self.expect(&TokenKind::RBracket, "`]`")?;
            return Ok(PlayerList::All);
        }
        let mut numbers = Vec::new();
        if !self.at(&TokenKind::RBracket) {
            loop {
                numbers.push(self.expect_int_literal()?);
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RBracket, "`]`")?;
        Ok(PlayerList::Explicit(numbers))
    }

    fn expect_int_literal(&mut self) -> Result<u32, Diagnostic> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::IntLit(value) => {
                self.advance();
                value.parse::<u32>().map_err(|_| {
                    Diagnostic::error(
                        token.span,
                        DiagnosticKind::IntegerOverflow { raw: value.clone() },
                    )
                })
            }
            _ => Err(Diagnostic::error(
                token.span,
                DiagnosticKind::ExpectedToken {
                    expected: "integer literal".to_string(),
                    found: token.kind.to_string(),
                },
            )),
        }
    }

    fn parse_grid_cell(&mut self) -> Result<GridCell, Diagnostic> {
        let token = self.peek().clone();
        match &token.kind {
            TokenKind::Ident(raw) => match parse_cell(raw) {
                Some(cell) => {
                    self.advance();
                    Ok(cell)
                }
                None => Err(self.invalid_grid_cell(&token)),
            },
            _ => Err(self.invalid_grid_cell(&token)),
        }
    }

    fn invalid_grid_cell(&self, token: &Token) -> Diagnostic {
        Diagnostic::error(
            token.span,
            DiagnosticKind::InvalidGridCell {
                raw: token_text(token),
            },
        )
    }
}

fn is_comparison(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::In
    )
}

fn token_text(token: &Token) -> String {
    match &token.kind {
        TokenKind::Ident(value) | TokenKind::IntLit(value) | TokenKind::FloatLit(value) => {
            value.clone()
        }
        TokenKind::Eof => "end of input".to_string(),
        kind => kind.to_string(),
    }
}

fn parse_cell(raw: &str) -> Option<GridCell> {
    let digit_index = raw.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = raw.split_at(digit_index);
    if letters.is_empty()
        || digits.is_empty()
        || !letters.chars().all(|c| c.is_ascii_alphabetic())
        || !digits.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let mut col: u32 = 0;
    for letter in letters.chars() {
        let value = letter.to_ascii_uppercase() as u32 - 'A' as u32 + 1;
        col = col.checked_mul(26)?.checked_add(value)?;
    }
    let row = digits.parse::<u32>().ok()?;
    let normalized = format!("{}{}", letters.to_ascii_uppercase(), digits);
    Some(GridCell {
        raw: normalized,
        col,
        row,
    })
}
