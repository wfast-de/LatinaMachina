use crate::{
    LanguageError,
    lexer::{Token, TokenKind},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Scribe(String),
    Repeat { count: usize, body: Vec<Statement> },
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
            TokenKind::Number(number) => usize::try_from(number).map_err(|_| {
                LanguageError::new(count_token.line, "Die Anzahl von repete ist zu groß")
            })?,
            _ => {
                return Err(LanguageError::new(
                    count_token.line,
                    "repete erwartet eine ganze Zahl",
                ));
            }
        };

        let body = self.parse_block(true)?;
        Ok(Statement::Repeat { count, body })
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
