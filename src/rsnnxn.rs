use crate::token::{Token, TokenKind};

pub struct Lexer {
    source: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    fn current_char(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.current_char()?;

        self.position += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.skip_whitespace();
                continue;
            }

            let line = self.line;
            let column = self.column;

            let kind = match ch {
                '(' => {
                    self.advance();
                    TokenKind::LeftParen
                }

                ')' => {
                    self.advance();
                    TokenKind::RightParen
                }

                '{' => {
                    self.advance();
                    TokenKind::LeftBrace
                }

                '}' => {
                    self.advance();
                    TokenKind::RightBrace
                }

                ';' => {
                    self.advance();
                    TokenKind::Semicolon
                }

                '"' => {
                    self.advance();

                    let mut value = String::new();

                    while let Some(c) = self.current_char() {
                        if c == '"' {
                            break;
                        }

                        value.push(c);
                        self.advance();
                    }

                    if self.current_char() == Some('"') {
                        self.advance();
                    }

                    TokenKind::String(value)
                }

                c if c.is_alphabetic() || c == '_' => {
                    let mut value = String::new();

                    while let Some(c) = self.current_char() {
                        if c.is_alphanumeric() || c == '_' {
                            value.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }

                    match value.as_str() {
                        "func" => TokenKind::Func,
                        "main" => TokenKind::Main,
                        "pultin" => TokenKind::Pultin,
                        _ => TokenKind::Identifier(value),
                    }
                }

                _ => {
                    self.advance();
                    continue;
                }
            };

            tokens.push(Token {
                kind,
                line,
                column,
            });
        }

        tokens.push(Token {
            kind: TokenKind::EOF,
            line: self.line,
            column: self.column,
        });

        tokens
    }
}
