use crate::error::{PageSmithError, Result};
use crate::sql::ast::*;
use crate::sql::lexer::Lexer;
use crate::sql::token::Token;
use crate::types::DataType;

pub fn parse_statement(input: &str) -> Result<Statement> {
    let tokens = Lexer::new(input).tokenize()?;
    Parser::new(tokens).parse_statement()
}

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

    pub fn parse_statement(&mut self) -> Result<Statement> {
        let statement = match self.peek() {
            Token::Create => self.parse_create_table()?,
            Token::Insert => self.parse_insert()?,
            Token::Select => self.parse_select()?,
            other => {
                return Err(PageSmithError::Parse(format!(
                    "expected CREATE, INSERT, or SELECT, found {:?}",
                    other
                )));
            }
        };

        self.consume_optional_semicolon()?;
        self.expect(&Token::Eof)?;

        Ok(statement)
    }

    fn parse_create_table(&mut self) -> Result<Statement> {
        self.expect(&Token::Create)?;
        self.expect(&Token::Table)?;

        let table_name = self.expect_identifier()?;

        self.expect(&Token::LParen)?;

        let mut columns = Vec::new();

        loop {
            let name = self.expect_identifier()?;
            let data_type = self.parse_data_type()?;

            columns.push(ColumnDef { name, data_type });

            if self.match_token(&Token::Comma) {
                continue;
            }

            break;
        }

        self.expect(&Token::RParen)?;

        Ok(Statement::CreateTable(CreateTableStatement {
            table_name,
            columns,
        }))
    }

    fn parse_insert(&mut self) -> Result<Statement> {
        self.expect(&Token::Insert)?;
        self.expect(&Token::Into)?;

        let table_name = self.expect_identifier()?;

        self.expect(&Token::Values)?;
        self.expect(&Token::LParen)?;

        let mut values = Vec::new();

        loop {
            values.push(self.parse_literal()?);

            if self.match_token(&Token::Comma) {
                continue;
            }

            break;
        }

        self.expect(&Token::RParen)?;

        Ok(Statement::Insert(InsertStatement { table_name, values }))
    }

    fn parse_select(&mut self) -> Result<Statement> {
        self.expect(&Token::Select)?;

        let projection = self.parse_projection()?;

        self.expect(&Token::From)?;

        let table_name = self.expect_identifier()?;

        let filter = if self.match_token(&Token::Where) {
            let column = self.expect_identifier()?;
            self.expect(&Token::Eq)?;
            let value = self.parse_literal()?;

            Some(WhereClause {
                column,
                op: ComparisonOp::Eq,
                value,
            })
        } else {
            None
        };

        Ok(Statement::Select(SelectStatement {
            table_name,
            projection,
            filter,
        }))
    }

    fn parse_projection(&mut self) -> Result<Projection> {
        if self.match_token(&Token::Star) {
            return Ok(Projection::All);
        }

        let mut columns = Vec::new();

        loop {
            columns.push(self.expect_identifier()?);

            if self.match_token(&Token::Comma) {
                continue;
            }

            break;
        }

        Ok(Projection::Columns(columns))
    }

    fn parse_data_type(&mut self) -> Result<DataType> {
        match self.advance() {
            Token::IntType => Ok(DataType::Int),
            Token::TextType => Ok(DataType::Text),
            Token::BoolType => Ok(DataType::Bool),
            other => Err(PageSmithError::Parse(format!(
                "expected data type, found {:?}",
                other
            ))),
        }
    }

    fn parse_literal(&mut self) -> Result<Literal> {
        match self.advance() {
            Token::IntLiteral(value) => Ok(Literal::Int(value)),
            Token::StringLiteral(value) => Ok(Literal::Text(value)),
            Token::True => Ok(Literal::Bool(true)),
            Token::False => Ok(Literal::Bool(false)),
            other => Err(PageSmithError::Parse(format!(
                "expected literal, found {:?}",
                other
            ))),
        }
    }

    fn expect_identifier(&mut self) -> Result<String> {
        match self.advance() {
            Token::Identifier(name) => Ok(name),
            other => Err(PageSmithError::Parse(format!(
                "expected identifier, found {:?}",
                other
            ))),
        }
    }

    fn consume_optional_semicolon(&mut self) -> Result<()> {
        if self.match_token(&Token::Semicolon) {
            Ok(())
        } else {
            Ok(())
        }
    }

    fn match_token(&mut self, expected: &Token) -> bool {
        if &self.peek() == expected {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, expected: &Token) -> Result<()> {
        let actual = self.advance();

        if &actual == expected {
            Ok(())
        } else {
            Err(PageSmithError::Parse(format!(
                "expected {:?}, found {:?}",
                expected, actual
            )))
        }
    }

    fn peek(&self) -> Token {
        self.tokens
            .get(self.position)
            .cloned()
            .unwrap_or(Token::Eof)
    }

    fn advance(&mut self) -> Token {
        let token = self.peek();
        self.position += 1;
        token
    }
}
