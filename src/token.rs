#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Func,
    Main,
    Ver,
    Pultin,

    Identifier(String),

    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),

    Equal,

    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,

    Semicolon,

    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}
