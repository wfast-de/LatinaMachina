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

impl DataType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Numerus => "numerus",
            Self::Textus => "textus",
            Self::Veritas => "veritas",
            Self::Nihil => "nihil",
        }
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonOperator {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    NotEqual,
    Equal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(Value),
    Reference(String),
    Comparison {
        left: Box<Expression>,
        operator: ComparisonOperator,
        right: Box<Expression>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScribeArgument {
    Text(String),
    Reference(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Scribe {
        argument: ScribeArgument,
        line: usize,
    },
    Repeat {
        count: usize,
        body: Vec<Statement>,
    },
    Declaration {
        name: String,
        value: Value,
        line: usize,
    },
    Conditional {
        branches: Vec<ConditionalBranch>,
        otherwise: Option<Vec<Statement>>,
    },
}

pub(crate) fn parse(tokens: Vec<Token>) -> Result<Vec<Statement>, LanguageError> {
    let mut parser = Parser {
        tokens,
        position: 0,
    };
    parser.parse_block(BlockMode::Program)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockMode {
    Program,
    Finis,
    ConditionalBranch,
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn parse_block(&mut self, mode: BlockMode) -> Result<Vec<Statement>, LanguageError> {
        let mut statements = Vec::new();

        while let Some(token) = self.peek() {
            match &token.kind {
                TokenKind::Finis => {
                    if mode == BlockMode::Program {
                        return Err(LanguageError::new(token.line, "finis inopinatus"));
                    }
                    return Ok(statements);
                }
                TokenKind::Sin => {
                    if mode == BlockMode::ConditionalBranch {
                        return Ok(statements);
                    }
                    return Err(LanguageError::new(
                        token.line,
                        "sin extra condicionem aut post alioquin non licet",
                    ));
                }
                TokenKind::Alioquin => {
                    if mode == BlockMode::ConditionalBranch {
                        return Ok(statements);
                    }
                    return Err(LanguageError::new(
                        token.line,
                        "alioquin extra condicionem aut plus quam semel non licet",
                    ));
                }
                TokenKind::Scribe => statements.push(self.parse_scribe()?),
                TokenKind::Repete => statements.push(self.parse_repeat()?),
                TokenKind::Si => statements.push(self.parse_conditional()?),
                TokenKind::Identifier(_) => statements.push(self.parse_declaration()?),
                _ => {
                    return Err(LanguageError::new(
                        token.line,
                        "Praeceptum hoc loco exspectatur",
                    ));
                }
            }
        }

        if mode != BlockMode::Program {
            let line = self.tokens.last().map_or(1, |token| token.line);
            return Err(LanguageError::new(
                line,
                "Grex sine verbo 'finis' terminatur",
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
            }) => Ok(Statement::Scribe {
                argument: ScribeArgument::Text(value),
                line,
            }),
            Some(Token {
                kind: TokenKind::Identifier(name),
                ..
            }) => Ok(Statement::Scribe {
                argument: ScribeArgument::Reference(name),
                line,
            }),
            Some(token) => Err(LanguageError::new(
                token.line,
                "scribe textum aut referentiam dati exspectat",
            )),
            None => Err(LanguageError::new(
                line,
                "scribe textum aut referentiam dati exspectat",
            )),
        }
    }

    fn parse_repeat(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let count_token = self
            .advance_option()
            .ok_or_else(|| LanguageError::new(line, "repete numerum repetitionum exspectat"))?;
        let count = match count_token.kind {
            TokenKind::Number(number)
                if number >= 0.0 && number.fract() == 0.0 && number <= usize::MAX as f64 =>
            {
                number as usize
            }
            TokenKind::Number(_) => {
                return Err(LanguageError::new(
                    count_token.line,
                    "repete numerum non negativum sine parte fracta exspectat",
                ));
            }
            _ => {
                return Err(LanguageError::new(
                    count_token.line,
                    "repete numerum exspectat",
                ));
            }
        };

        let body = self.parse_block(BlockMode::Finis)?;
        self.consume_finis()?;
        Ok(Statement::Repeat { count, body })
    }

    fn parse_conditional(&mut self) -> Result<Statement, LanguageError> {
        let si = self.advance();
        let mut branches = Vec::new();
        let condition = self.parse_condition(si.line, "si")?;
        let body = self.parse_block(BlockMode::ConditionalBranch)?;
        branches.push(ConditionalBranch {
            condition,
            body,
            line: si.line,
        });

        loop {
            let Some(token) = self.peek().cloned() else {
                return Err(LanguageError::new(
                    si.line,
                    "Conditio sine verbo 'finis' terminatur",
                ));
            };

            match token.kind {
                TokenKind::Sin => {
                    self.advance();
                    let condition = self.parse_condition(token.line, "sin")?;
                    let body = self.parse_block(BlockMode::ConditionalBranch)?;
                    branches.push(ConditionalBranch {
                        condition,
                        body,
                        line: token.line,
                    });
                }
                TokenKind::Alioquin => {
                    self.advance();
                    let otherwise = self.parse_block(BlockMode::Finis)?;
                    self.consume_finis()?;
                    return Ok(Statement::Conditional {
                        branches,
                        otherwise: Some(otherwise),
                    });
                }
                TokenKind::Finis => {
                    self.advance();
                    return Ok(Statement::Conditional {
                        branches,
                        otherwise: None,
                    });
                }
                _ => unreachable!("ramus conditionalis terminatore noto terminatur"),
            }
        }
    }

    fn parse_condition(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let left = self.parse_expression_operand(keyword_line, keyword)?;

        let operator = match self.peek().map(|token| &token.kind) {
            Some(TokenKind::GreaterThan) => Some(ComparisonOperator::GreaterThan),
            Some(TokenKind::GreaterThanOrEqual) => Some(ComparisonOperator::GreaterThanOrEqual),
            Some(TokenKind::LessThan) => Some(ComparisonOperator::LessThan),
            Some(TokenKind::LessThanOrEqual) => Some(ComparisonOperator::LessThanOrEqual),
            Some(TokenKind::NotEqual) => Some(ComparisonOperator::NotEqual),
            Some(TokenKind::Aequalis) => Some(ComparisonOperator::Equal),
            _ => None,
        };

        let Some(operator) = operator else {
            return Ok(left);
        };

        self.advance();
        let right = self.parse_expression_operand(keyword_line, keyword)?;
        Ok(Expression::Comparison {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    fn parse_expression_operand(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let token = self.advance_option().ok_or_else(|| {
            LanguageError::new(
                keyword_line,
                format!("Conditio post '{keyword}' exspectatur"),
            )
        })?;

        match token.kind {
            TokenKind::Identifier(name) => Ok(Expression::Reference(name)),
            TokenKind::Number(number) => Ok(Expression::Literal(Value::Numerus(number))),
            TokenKind::String(text) => Ok(Expression::Literal(Value::Textus(text))),
            TokenKind::Verum => Ok(Expression::Literal(Value::Veritas(true))),
            TokenKind::Falsum => Ok(Expression::Literal(Value::Veritas(false))),
            TokenKind::Nihil => Ok(Expression::Literal(Value::Nihil)),
            _ => Err(LanguageError::new(
                token.line,
                format!("Conditio post '{keyword}' invalida est"),
            )),
        }
    }

    fn parse_declaration(&mut self) -> Result<Statement, LanguageError> {
        let name_token = self.advance();
        let TokenKind::Identifier(name) = name_token.kind else {
            unreachable!("parse_declaration tantum nominibus vocatur");
        };

        let explicit_type = match self.advance_option() {
            Some(Token {
                kind: TokenKind::Est,
                ..
            }) => None,
            Some(Token {
                kind: TokenKind::Numerus,
                line,
            }) => Some((DataType::Numerus, line)),
            Some(Token {
                kind: TokenKind::Textus,
                line,
            }) => Some((DataType::Textus, line)),
            Some(Token {
                kind: TokenKind::Veritas,
                line,
            }) => Some((DataType::Veritas, line)),
            Some(Token {
                kind: TokenKind::Nihil,
                line,
            }) => Some((DataType::Nihil, line)),
            Some(token) => {
                return Err(LanguageError::new(
                    token.line,
                    format!(
                        "Declaratio {name} verbum 'est' aut adnotationem generis explicitam exspectat"
                    ),
                ));
            }
            None => {
                return Err(LanguageError::new(
                    name_token.line,
                    format!("Declaratio {name} verbum 'est' aut adnotationem generis exspectat"),
                ));
            }
        };

        if explicit_type.is_some() {
            self.expect_est(&name)?;
        }

        let value_token = self.advance_option().ok_or_else(|| {
            LanguageError::new(
                name_token.line,
                format!("Declaratio {name} valorem exspectat"),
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
                    format!("Declaratio {name} numerum, textum, verum, falsum aut nihil exspectat"),
                ));
            }
        };

        if let Some((expected_type, type_line)) = explicit_type {
            if expected_type == DataType::Nihil {
                return Err(LanguageError::new(
                    type_line,
                    "nihil ut genus variabilis ordinariae non licet",
                ));
            }

            let actual_type = value.data_type();
            if expected_type != actual_type {
                return Err(LanguageError::new(
                    value_token.line,
                    format!(
                        "Conflictus generis in {name}: genus '{}' valorem eiusdem generis requirit, sed genus '{}' inventum est",
                        expected_type.name(),
                        actual_type.name(),
                    ),
                ));
            }
        }

        Ok(Statement::Declaration {
            name,
            value,
            line: name_token.line,
        })
    }

    fn expect_est(&mut self, name: &str) -> Result<(), LanguageError> {
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Est,
                ..
            }) => Ok(()),
            Some(token) => Err(LanguageError::new(
                token.line,
                format!("Declaratio {name} verbum 'est' statim ante valorem exspectat"),
            )),
            None => Err(LanguageError::new(
                self.tokens.last().map_or(1, |token| token.line),
                format!("Declaratio {name} verbum 'est' statim ante valorem exspectat"),
            )),
        }
    }

    fn consume_finis(&mut self) -> Result<(), LanguageError> {
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Finis,
                ..
            }) => Ok(()),
            Some(token) => Err(LanguageError::new(token.line, "finis exspectatur")),
            None => Err(LanguageError::new(
                self.tokens.last().map_or(1, |token| token.line),
                "finis exspectatur",
            )),
        }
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
