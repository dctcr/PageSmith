use crate::error::{PageSmithError, Result};
use crate::sql::token::Token;

pub struct Lexer {
    chars: Vec<char>,
    position: usize,
}

impl<'a> Lexer {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().collect(),
            position: 0,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek_char() {
            match ch {
                c if c.is_whitespace() => {
                    self.advance();
                }

                '(' => {
                    self.advance();
                    tokens.push(Token::LParen);
                }

                ')' => {
                    self.advance();
                    tokens.push(Token::RParen);
                }

                ',' => {
                    self.advance();
                    tokens.push(Token::Comma);
                }

                ';' => {
                    self.advance();
                    tokens.push(Token::Semicolon);
                }

                '*' => {
                    self.advance();
                    tokens.push(Token::Star);
                }

                '\'' => {
                    tokens.push(self.read_string()?);
                }

                c if c.is_ascii_digit() => {
                    tokens.push(self.read_number()?);
                }

                c if is_identifier_start(c) => {
                    tokens.push(self.read_identifier_or_keyword());
                }

                other => {
                    return Err(PageSmithError::Lex(format!(
                        "unexpected character '{}'",
                        other
                    )))
                }
            }
        }

        tokens.push(Token::Eof);
        Ok(tokens)
    }

    fn peek_char(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn read_string(&mut self) -> Result<Token> {
        self.advance();

        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch == '\'' {
                let value: String = self.chars[start..self.position].iter().collect();
                self.advance();
                return Ok(Token::StringLiteral(value));
            }

            self.advance();
        }

        Err(PageSmithError::Lex("unterminated string literal".to_string()))
    }

    fn read_number(&mut self) -> Result<Token> {
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if !ch.is_ascii_digit() {
                break;
            }

            self.advance();
        }

        let raw: String = self.chars[start..self.position].iter().collect();
        let value = raw
            .parse::<i64>()
            .map_err(|_| PageSmithError::Lex(format!("invalid integer literal '{}'", raw)))?;

        Ok(Token::IntLiteral(value))
    }

    fn read_identifier_or_keyword(&mut self) -> Token {
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if !is_identifier_part(ch) {
                break;
            }

            self.advance();
        }

        let raw: String = self.chars[start..self.position].iter().collect();

        match raw.to_ascii_uppercase().as_str() {
            "CREATE" => Token::Create,
            "TABLE" => Token::Table,
            "INSERT" => Token::Insert,
            "INTO" => Token::Into,
            "VALUES" => Token::Values,
            "SELECT" => Token::Select,
            "FROM" => Token::From,
            "WHERE" => Token::Where,
            "INT" => Token::IntType,
            "TEXT" => Token::TextType,
            "BOOL" => Token::BoolType,
            "TRUE" => Token::True,
            "FALSE" => Token::False,
            _ => Token::Identifier(raw)
        }
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_identifier_part(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}