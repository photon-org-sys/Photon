use crate::token::{Token, TokenKind};
use crate::error::PhotonError;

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

    fn read_string(&mut self) -> Result<String, PhotonError> {
        self.advance();

        let mut value = String::new();

        while let Some(ch) = self.current_char() {
            if ch == '"' {
                self.advance();
                return Ok(value);
            }

            value.push(ch);
            self.advance();
        }

        Err(PhotonError::new(
            "Unterminated string",
            self.line,
            self.column,
        ))
    }

    fn read_number(&mut self) -> Result<TokenKind, PhotonError> {
        let mut value = String::new();

        while let Some(ch) = self.current_char() {
            if ch.is_ascii_digit() {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if self.current_char() == Some('.') {
            value.push('.');
            self.advance();

            let mut has_digit = false;

            while let Some(ch) = self.current_char() {
                if ch.is_ascii_digit() {
                    value.push(ch);
                    has_digit = true;
                    self.advance();
                } else {
                    break;
                }
            }

            if !has_digit {
                return Err(PhotonError::new(
                    "Invalid float number",
                    self.line,
                    self.column,
                ));
            }

            let number = value.parse::<f64>().map_err(|_| {
                PhotonError::new(
                    "Float number out of range",
                    self.line,
                    self.column,
                )
            })?;

            Ok(TokenKind::Float(number))
        } else {
            let number = value.parse::<i64>().map_err(|_| {
                PhotonError::new(
                    "Integer number out of range",
                    self.line,
                    self.column,
                )
            })?;

            Ok(TokenKind::Integer(number))
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut value = String::new();

        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '_' {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        value
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, PhotonError> {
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

                '=' => {
                    self.advance();
                    TokenKind::Equal
                }

                '"' => TokenKind::String(self.read_string()?),

                '0'..='9' => self.read_number()?,

                c if c.is_alphabetic() || c == '_' => {
                    let value = self.read_identifier();

                    match value.as_str() {
                        "func" => TokenKind::Func,
                        "main" => TokenKind::Main,
                        "ver" => TokenKind::Ver,
                        "pultin" => TokenKind::Pultin,
                        "true" => TokenKind::Boolean(true),
                        "false" => TokenKind::Boolean(false),
                        _ => TokenKind::Identifier(value),
                    }
                }

                _ => {
                    return Err(PhotonError::new(
                        format!("Unexpected character '{}'", ch),
                        line,
                        column,
                    ));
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

        Ok(tokens)
    }
}
