#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Create,
    Table,
    Insert,
    Into,
    Values,
    Select,
    From,
    Where,

    IntType,
    TextType,
    BoolType,

    True,
    False,

    Identifier(String),
    IntLiteral(i64),
    StringLiteral(String),

    Star,
    Comma,
    Semicolon,
    LParen,
    RParen,
    Eq,

    Eof,
}