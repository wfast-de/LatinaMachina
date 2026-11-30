use crate::{
    LanguageError,
    lexer::{Token, TokenKind},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Numerus,
    Textus,
    Veritas,
    Nihil,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Numerus(f64),
    Textus(String),
    Veritas(bool),
    Nihil,
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::Numerus(_) => DataType::Numerus,
            Self::Textus(_) => DataType::Textus,
            Self::Veritas(_) => DataType::Veritas,
            Self::Nihil => DataType::Nihil,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Scribe(String),
    Repeat {
        count: usize,
        body: Vec<Statement>,
    },
    Declaration {
        name: String,
        value: Value,
        line: usize,
    },
}

pub(crate) fn parse(tokens: Vec<Token>) -> Result<Vec<Statement>, LanguageError> {
    let mut parser = Parser {
        tokens,
        position: 0,
    };
    parser.parse_block(false)
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn parse_block(&mut self, nested: bool) -> Result<Vec<Statement>, LanguageError> {
        let mut statements = Vec::new();

        while let Some(token) = self.peek() {
            match &token.kind {
                TokenKind::Finis => {
                    if !nested {
                        return Err(LanguageError::new(token.line, "Unerwartetes finis"));
                    }
                    self.position += 1;
                    return Ok(statements);
                }
                TokenKind::Scribe => statements.push(self.parse_scribe()?),
                TokenKind::Repete => statements.push(self.parse_repeat()?),
                TokenKind::Identifier(_) => statements.push(self.parse_declaration()?),
                _ => {
                    return Err(LanguageError::new(
                        token.line,
                        "An dieser Stelle wird eine Anweisung erwartet",
                    ));
                }
            }
        }

        if nested {
            let line = self.tokens.last().map_or(1, |token| token.line);
            return Err(LanguageError::new(
                line,
                "Block endet ohne abschließendes finis",
            ));
        }

        Ok(statements)
    }

    fn parse_scribe(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::String(value),
                ..
            }) => Ok(Statement::Scribe(value)),
            Some(token) => Err(LanguageError::new(
                token.line,
                "scribe erwartet einen String in doppelten Anführungszeichen",
            )),
            None => Err(LanguageError::new(line, "scribe erwartet einen String")),
        }
    }

    fn parse_repeat(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let count_token = self
            .advance_option()
            .ok_or_else(|| LanguageError::new(line, "repete erwartet eine Anzahl"))?;
        let count = match count_token.kind {
            TokenKind::Number(number)
                if number >= 0.0 && number.fract() == 0.0 && number <= usize::MAX as f64 =>
            {
                number as usize
            }
            TokenKind::Number(_) => {
                return Err(LanguageError::new(
                    count_token.line,
                    "repete erwartet eine nichtnegative ganze Zahl",
                ));
            }
            _ => {
                return Err(LanguageError::new(
                    count_token.line,
                    "repete erwartet eine Zahl",
                ));
            }
        };

        let body = self.parse_block(true)?;
        Ok(Statement::Repeat { count, body })
    }

    fn parse_declaration(&mut self) -> Result<Statement, LanguageError> {
        let name_token = self.advance();
        let TokenKind::Identifier(name) = name_token.kind else {
            unreachable!("parse_declaration wird nur für Bezeichner aufgerufen");
        };

        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Est,
                ..
            }) => {}
            Some(token) => {
                return Err(LanguageError::new(
                    token.line,
                    format!("Deklaration von {name} erwartet das Schlüsselwort est"),
                ));
            }
            None => {
                return Err(LanguageError::new(
                    name_token.line,
                    format!("Deklaration von {name} erwartet das Schlüsselwort est"),
                ));
            }
        }

        let value_token = self.advance_option().ok_or_else(|| {
            LanguageError::new(
                name_token.line,
                format!("Deklaration von {name} erwartet einen Wert"),
            )
        })?;

        let value = match value_token.kind {
            TokenKind::Number(number) => Value::Numerus(number),
            TokenKind::String(text) => Value::Textus(text),
            TokenKind::Verum => Value::Veritas(true),
            TokenKind::Falsum => Value::Veritas(false),
            TokenKind::Nihil => Value::Nihil,
            _ => {
                return Err(LanguageError::new(
                    value_token.line,
                    format!(
                        "Deklaration von {name} erwartet eine Zahl, einen Text, verum, falsum oder nihil"
                    ),
                ));
            }
        };

        Ok(Statement::Declaration {
            name,
            value,
            line: name_token.line,
        })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].clone();
        self.position += 1;
        token
    }

    fn advance_option(&mut self) -> Option<Token> {
        self.peek().cloned().map(|_| self.advance())
    }
}
