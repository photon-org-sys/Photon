use crate::ast::{Expression, Function, Program, Statement};
use crate::error::PhotonError;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();

        if token.kind != TokenKind::EOF {
            self.position += 1;
        }

        token
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token, PhotonError> {
        if self.current().kind == kind {
            Ok(self.advance())
        } else {
            let token = self.current();

            Err(PhotonError::new(
                format!("Expected {:?}, found {:?}", kind, token.kind),
                token.line,
                token.column,
            ))
        }
    }

    pub fn parse(&mut self) -> Result<Program, PhotonError> {
        let mut functions = Vec::new();

        while self.current().kind != TokenKind::EOF {
            functions.push(self.parse_function()?);
        }

        Ok(Program { functions })
    }

    fn parse_function(&mut self) -> Result<Function, PhotonError> {
        self.expect(TokenKind::Func)?;
        self.expect(TokenKind::Main)?;
        self.expect(TokenKind::LeftParen)?;
        self.expect(TokenKind::RightParen)?;
        self.expect(TokenKind::LeftBrace)?;

        let mut body = Vec::new();

        while self.current().kind != TokenKind::RightBrace
            && self.current().kind != TokenKind::EOF
        {
            body.push(self.parse_statement()?);
        }

        self.expect(TokenKind::RightBrace)?;

        Ok(Function {
            name: "main".to_string(),
            body,
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, PhotonError> {
        match self.current().kind {
            TokenKind::Ver => self.parse_variable_declaration(),
            TokenKind::Pultin => self.parse_print_statement(),

            _ => {
                let token = self.current();

                Err(PhotonError::new(
                    "Expected variable declaration or pultin",
                    token.line,
                    token.column,
                ))
            }
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<Statement, PhotonError> {
        self.expect(TokenKind::Ver)?;

        let token = self.advance();

        let name = match token.kind {
            TokenKind::Identifier(name) => name,

            _ => {
                return Err(PhotonError::new(
                    "Expected variable name",
                    token.line,
                    token.column,
                ));
            }
        };

        self.expect(TokenKind::Equal)?;

        let has_parentheses =
            self.current().kind == TokenKind::LeftParen;

        if has_parentheses {
            self.advance();
        }

        let value = self.parse_expression()?;

        if has_parentheses {
            self.expect(TokenKind::RightParen)?;
        }

        self.expect(TokenKind::Semicolon)?;

        Ok(Statement::VariableDeclaration {
            name,
            value,
        })
    }

    fn parse_print_statement(&mut self) -> Result<Statement, PhotonError> {
        self.expect(TokenKind::Pultin)?;
        self.expect(TokenKind::LeftParen)?;

        let expression = self.parse_expression()?;

        self.expect(TokenKind::RightParen)?;
        self.expect(TokenKind::Semicolon)?;

        Ok(Statement::Print(expression))
    }

    fn parse_expression(&mut self) -> Result<Expression, PhotonError> {
        let token = self.current().clone();

        match token.kind {
            TokenKind::String(value) => {
                self.advance();
                Ok(Expression::String(value))
            }

            TokenKind::Integer(value) => {
                self.advance();
                Ok(Expression::Integer(value))
            }

            TokenKind::Float(value) => {
                self.advance();
                Ok(Expression::Float(value))
            }

            TokenKind::Boolean(value) => {
                self.advance();
                Ok(Expression::Boolean(value))
            }

            TokenKind::Identifier(name) => {
                self.advance();
                Ok(Expression::Variable(name))
            }

            _ => Err(PhotonError::new(
                "Expected a valid expression",
                token.line,
                token.column,
            )),
        }
    }
}
