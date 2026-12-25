use crate::diagnostics::{Diagnostic, DiagnosticKind, Span};
use std::fmt;

/// Every reserved FootballScript keyword in sorted order.
pub const KEYWORDS: &[&str] = &[
    "and",
    "asc",
    "because",
    "block",
    "by",
    "decision",
    "desc",
    "do",
    "else",
    "end",
    "false",
    "for",
    "if",
    "in",
    "let",
    "not",
    "opponent",
    "opponents",
    "or",
    "order",
    "region",
    "set",
    "teammate",
    "teammates",
    "then",
    "true",
    "use",
    "where",
];

/// A single token with its source span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// Lexical token categories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Ident(String),
    IntLit(String),
    FloatLit(String),
    StringLit(String),

    Let,
    Set,
    If,
    Then,
    Else,
    End,
    For,
    In,
    Order,
    By,
    Asc,
    Desc,
    Where,
    Do,
    Block,
    Use,
    Decision,
    Because,
    And,
    Or,
    Not,
    True,
    False,
    Teammate,
    Opponent,
    Teammates,
    Opponents,
    Region,

    Colon,
    Comma,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Plus,
    Minus,
    Star,
    Assign,
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    Ellipsis,

    Eof,
}

impl TokenKind {
    /// The keyword string for keyword tokens, `None` otherwise.
    pub fn keyword_name(&self) -> Option<&'static str> {
        match self {
            TokenKind::Let => Some("let"),
            TokenKind::Set => Some("set"),
            TokenKind::If => Some("if"),
            TokenKind::Then => Some("then"),
            TokenKind::Else => Some("else"),
            TokenKind::End => Some("end"),
            TokenKind::For => Some("for"),
            TokenKind::In => Some("in"),
            TokenKind::Order => Some("order"),
            TokenKind::By => Some("by"),
            TokenKind::Asc => Some("asc"),
            TokenKind::Desc => Some("desc"),
            TokenKind::Where => Some("where"),
            TokenKind::Do => Some("do"),
            TokenKind::Block => Some("block"),
            TokenKind::Use => Some("use"),
            TokenKind::Decision => Some("decision"),
            TokenKind::Because => Some("because"),
            TokenKind::And => Some("and"),
            TokenKind::Or => Some("or"),
            TokenKind::Not => Some("not"),
            TokenKind::True => Some("true"),
            TokenKind::False => Some("false"),
            TokenKind::Teammate => Some("teammate"),
            TokenKind::Opponent => Some("opponent"),
            TokenKind::Teammates => Some("teammates"),
            TokenKind::Opponents => Some("opponents"),
            TokenKind::Region => Some("region"),
            _ => None,
        }
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Ident(name) => write!(f, "identifier `{name}`"),
            TokenKind::IntLit(value) => write!(f, "integer `{value}`"),
            TokenKind::FloatLit(value) => write!(f, "number `{value}`"),
            TokenKind::StringLit(_) => f.write_str("string literal"),
            TokenKind::Colon => f.write_str("`:`"),
            TokenKind::Comma => f.write_str("`,`"),
            TokenKind::LParen => f.write_str("`(`"),
            TokenKind::RParen => f.write_str("`)`"),
            TokenKind::LBracket => f.write_str("`[`"),
            TokenKind::RBracket => f.write_str("`]`"),
            TokenKind::Plus => f.write_str("`+`"),
            TokenKind::Minus => f.write_str("`-`"),
            TokenKind::Star => f.write_str("`*`"),
            TokenKind::Assign => f.write_str("`=`"),
            TokenKind::Eq => f.write_str("`==`"),
            TokenKind::NotEq => f.write_str("`!=`"),
            TokenKind::Lt => f.write_str("`<`"),
            TokenKind::Le => f.write_str("`<=`"),
            TokenKind::Gt => f.write_str("`>`"),
            TokenKind::Ge => f.write_str("`>=`"),
            TokenKind::Ellipsis => f.write_str("`...`"),
            TokenKind::Eof => f.write_str("end of input"),
            kind => match kind.keyword_name() {
                Some(name) => write!(f, "`{name}`"),
                None => unreachable!(),
            },
        }
    }
}

/// Scans UTF-8 FootballScript source into a token stream terminated by `Eof`.
pub fn tokenize(src: &str) -> Result<Vec<Token>, Diagnostic> {
    Lexer::new(src).run()
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn run(mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia();
            let start = self.pos_now();
            let Some(ch) = self.peek() else {
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: Span::new(start, start),
                });
                return Ok(tokens);
            };
            let kind = self.scan_token(ch, start)?;
            tokens.push(Token {
                kind,
                span: Span::new(start, self.pos_now()),
            });
        }
    }

    fn pos_now(&self) -> crate::diagnostics::Position {
        crate::diagnostics::Position::new(self.pos, self.line, self.col)
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn peek_nth(&self, n: usize) -> Option<char> {
        self.src[self.pos..].chars().nth(n)
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn error(&self, span: Span, kind: DiagnosticKind) -> Diagnostic {
        Diagnostic::error(span, kind)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(ch) if ch.is_whitespace() => {
                    self.bump();
                }
                Some('#') => {
                    while let Some(ch) = self.peek() {
                        if ch == '\n' || ch == '\r' {
                            break;
                        }
                        self.bump();
                    }
                }
                _ => break,
            }
        }
    }

    fn scan_token(
        &mut self,
        ch: char,
        start: crate::diagnostics::Position,
    ) -> Result<TokenKind, Diagnostic> {
        match ch {
            'a'..='z' | 'A'..='Z' | '_' => Ok(self.scan_ident_or_keyword()),
            '0'..='9' => self.scan_number(start),
            '.' => self.scan_dot(start),
            '"' => self.scan_string(start),
            ':' => {
                self.bump();
                Ok(TokenKind::Colon)
            }
            ',' => {
                self.bump();
                Ok(TokenKind::Comma)
            }
            '(' => {
                self.bump();
                Ok(TokenKind::LParen)
            }
            ')' => {
                self.bump();
                Ok(TokenKind::RParen)
            }
            '[' => {
                self.bump();
                Ok(TokenKind::LBracket)
            }
            ']' => {
                self.bump();
                Ok(TokenKind::RBracket)
            }
            '+' => {
                self.bump();
                Ok(TokenKind::Plus)
            }
            '-' => {
                self.bump();
                Ok(TokenKind::Minus)
            }
            '*' => {
                self.bump();
                Ok(TokenKind::Star)
            }
            '=' => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    Ok(TokenKind::Eq)
                } else {
                    Ok(TokenKind::Assign)
                }
            }
            '!' => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    Ok(TokenKind::NotEq)
                } else {
                    Err(self.error(
                        Span::new(start, self.pos_now()),
                        DiagnosticKind::UnexpectedCharacter { ch: '!' },
                    ))
                }
            }
            '<' => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    Ok(TokenKind::Le)
                } else {
                    Ok(TokenKind::Lt)
                }
            }
            '>' => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    Ok(TokenKind::Ge)
                } else {
                    Ok(TokenKind::Gt)
                }
            }
            '/' => {
                self.bump();
                Err(self.error(
                    Span::new(start, self.pos_now()),
                    DiagnosticKind::DivisionNotSupported,
                ))
            }
            _ => {
                self.bump();
                Err(self.error(
                    Span::new(start, self.pos_now()),
                    DiagnosticKind::UnexpectedCharacter { ch },
                ))
            }
        }
    }

    fn scan_ident_or_keyword(&mut self) -> TokenKind {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.bump();
            } else {
                break;
            }
        }
        let text = &self.src[start..self.pos];
        match text {
            "let" => TokenKind::Let,
            "set" => TokenKind::Set,
            "if" => TokenKind::If,
            "then" => TokenKind::Then,
            "else" => TokenKind::Else,
            "end" => TokenKind::End,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "order" => TokenKind::Order,
            "by" => TokenKind::By,
            "asc" => TokenKind::Asc,
            "desc" => TokenKind::Desc,
            "where" => TokenKind::Where,
            "do" => TokenKind::Do,
            "block" => TokenKind::Block,
            "use" => TokenKind::Use,
            "decision" => TokenKind::Decision,
            "because" => TokenKind::Because,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "teammate" => TokenKind::Teammate,
            "opponent" => TokenKind::Opponent,
            "teammates" => TokenKind::Teammates,
            "opponents" => TokenKind::Opponents,
            "region" => TokenKind::Region,
            _ => TokenKind::Ident(text.to_string()),
        }
    }

    fn scan_number(
        &mut self,
        start: crate::diagnostics::Position,
    ) -> Result<TokenKind, Diagnostic> {
        let byte_start = self.pos;
        self.scan_digits();
        if self.peek() == Some('.') && self.peek_nth(1) != Some('.') {
            self.bump();
            self.scan_digits();
            self.reject_scientific(start)?;
            return Ok(TokenKind::FloatLit(
                self.src[byte_start..self.pos].to_string(),
            ));
        }
        self.reject_scientific(start)?;
        Ok(TokenKind::IntLit(
            self.src[byte_start..self.pos].to_string(),
        ))
    }

    fn scan_dot(&mut self, start: crate::diagnostics::Position) -> Result<TokenKind, Diagnostic> {
        if self.peek_nth(1) == Some('.') {
            if self.peek_nth(2) == Some('.') {
                self.bump();
                self.bump();
                self.bump();
                Ok(TokenKind::Ellipsis)
            } else {
                self.bump();
                self.bump();
                Err(self.error(
                    Span::new(start, self.pos_now()),
                    DiagnosticKind::InvalidToken {
                        found: "..".to_string(),
                    },
                ))
            }
        } else if matches!(self.peek_nth(1), Some(ch) if ch.is_ascii_digit()) {
            let byte_start = self.pos;
            self.bump();
            self.scan_digits();
            self.reject_scientific(start)?;
            Ok(TokenKind::FloatLit(
                self.src[byte_start..self.pos].to_string(),
            ))
        } else {
            self.bump();
            Err(self.error(
                Span::new(start, self.pos_now()),
                DiagnosticKind::UnexpectedCharacter { ch: '.' },
            ))
        }
    }

    fn scan_digits(&mut self) {
        while matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
            self.bump();
        }
    }

    fn reject_scientific(&mut self, start: crate::diagnostics::Position) -> Result<(), Diagnostic> {
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.bump();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.bump();
            }
            self.scan_digits();
            return Err(self.error(
                Span::new(start, self.pos_now()),
                DiagnosticKind::ScientificNotationNotSupported,
            ));
        }
        Ok(())
    }

    fn scan_string(
        &mut self,
        start: crate::diagnostics::Position,
    ) -> Result<TokenKind, Diagnostic> {
        self.bump();
        let content_start = self.pos;
        loop {
            match self.peek() {
                None => {
                    return Err(self.error(
                        Span::new(start, self.pos_now()),
                        DiagnosticKind::UnterminatedString,
                    ));
                }
                Some('"') => {
                    let content = self.src[content_start..self.pos].to_string();
                    self.bump();
                    return Ok(TokenKind::StringLit(content));
                }
                Some('\n') | Some('\r') => {
                    return Err(self.error(
                        Span::new(start, self.pos_now()),
                        DiagnosticKind::NewlineInString,
                    ));
                }
                Some(_) => {
                    self.bump();
                }
            }
        }
    }
}
