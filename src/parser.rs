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
    Collectio,
}

impl DataType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Numerus => "numerus",
            Self::Textus => "textus",
            Self::Veritas => "veritas",
            Self::Nihil => "nihil",
            Self::Collectio => "collectio",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Numerus(f64),
    Textus(String),
    Veritas(bool),
    Nihil,
    Collection(Vec<Value>),
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::Numerus(_) => DataType::Numerus,
            Self::Textus(_) => DataType::Textus,
            Self::Veritas(_) => DataType::Veritas,
            Self::Nihil => DataType::Nihil,
            Self::Collection(_) => DataType::Collectio,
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
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOperator {
    And,
    Or,
    Xor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(Value),
    Reference(String),
    Pars(LoopReference),
    Index(LoopReference),
    Collection(Vec<Expression>),
    Comparison {
        left: Box<Expression>,
        operator: ComparisonOperator,
        right: Box<Expression>,
    },
    Logical {
        left: Box<Expression>,
        operator: LogicalOperator,
        right: Box<Expression>,
    },
    Not(Box<Expression>),
    Arithmetic {
        left: Box<Expression>,
        operator: ArithmeticOperator,
        right: Box<Expression>,
    },
    Negate(Box<Expression>),
    Conditional {
        branches: Vec<ConditionalExpressionBranch>,
        otherwise: Option<Box<Expression>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalExpressionBranch {
    pub condition: Expression,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopReference {
    Current,
    Prior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopTarget {
    Current,
    Prior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrammaticalNumber {
    Singular,
    Plural,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RepeatSource {
    Count(usize),
    Range { start: Expression, end: Expression },
    Collection(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScribeArgument {
    Text(String),
    Reference(String),
    Pars(LoopReference),
    Index(LoopReference),
    Expression(Expression),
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
    RangeRepeat {
        start: Expression,
        end: Expression,
        body: Vec<Statement>,
        line: usize,
    },
    CollectionRepeat {
        collection: Expression,
        body: Vec<Statement>,
        line: usize,
    },
    Add {
        value: Expression,
        collection: String,
        line: usize,
    },
    Praeteri(LoopTarget),
    Exi(LoopTarget),
    Declaration {
        name: String,
        initializer: Expression,
        expected_type: Option<DataType>,
        number: GrammaticalNumber,
        line: usize,
    },
    Assignment {
        name: String,
        value: Expression,
        number: GrammaticalNumber,
        line: usize,
    },
    Collect {
        name: String,
        declare: bool,
        source: RepeatSource,
        body: Vec<Statement>,
        value: Expression,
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
        loop_depth: 0,
        value_loop_depth: 0,
        collection_loop_depth: 0,
        conditional_expression_allowed: false,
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
    loop_depth: usize,
    value_loop_depth: usize,
    collection_loop_depth: usize,
    conditional_expression_allowed: bool,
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
                TokenKind::Adde => statements.push(self.parse_add()?),
                TokenKind::Praeteri => statements.push(self.parse_loop_control(true)?),
                TokenKind::Exi => statements.push(self.parse_loop_control(false)?),
                TokenKind::Si => statements.push(self.parse_conditional()?),
                TokenKind::Identifier(_) => statements.push(self.parse_declaration()?),
                TokenKind::Pars => {
                    return Err(LanguageError::new(
                        token.line,
                        "Pars legi tantum potest neque declarari aut assignari",
                    ));
                }
                TokenKind::Index => {
                    return Err(LanguageError::new(
                        token.line,
                        "Index legi tantum potest neque declarari aut assignari",
                    ));
                }
                TokenKind::Prior => {
                    return Err(LanguageError::new(
                        token.line,
                        "prior sine Pars, exi aut praeteri adhiberi non potest",
                    ));
                }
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
        let expression = self.parse_expression(line, "scribe")?;
        let argument = match expression {
            Expression::Literal(Value::Textus(text)) => ScribeArgument::Text(text),
            Expression::Reference(name) => ScribeArgument::Reference(name),
            Expression::Pars(reference) => ScribeArgument::Pars(reference),
            Expression::Index(reference) => ScribeArgument::Index(reference),
            expression => ScribeArgument::Expression(expression),
        };
        Ok(Statement::Scribe { argument, line })
    }

    fn parse_repeat(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Per)) {
            return self.parse_collection_repeat(line);
        }
        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Ab)) {
            return self.parse_range_repeat(line);
        }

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

        let body = self.parse_loop_body(false, false)?;
        Ok(Statement::Repeat { count, body })
    }

    fn parse_add(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let value = self.parse_expression(line, "adde")?;

        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Ad,
                ..
            }) => {}
            Some(token) => {
                return Err(LanguageError::new(
                    token.line,
                    "adde verbum 'ad' post valorem exspectat",
                ));
            }
            None => {
                return Err(LanguageError::new(
                    line,
                    "adde verbum 'ad' post valorem exspectat",
                ));
            }
        }

        let collection = match self.advance_option() {
            Some(Token {
                kind: TokenKind::Identifier(name),
                ..
            }) => name,
            Some(token) => {
                return Err(LanguageError::new(
                    token.line,
                    "adde nomen collectionis post 'ad' exspectat",
                ));
            }
            None => {
                return Err(LanguageError::new(
                    line,
                    "adde nomen collectionis post 'ad' exspectat",
                ));
            }
        };

        Ok(Statement::Add {
            value,
            collection,
            line,
        })
    }

    fn parse_collection_repeat(&mut self, line: usize) -> Result<Statement, LanguageError> {
        self.advance();
        let collection = self.parse_expression(line, "per")?;
        let body = self.parse_loop_body(true, true)?;

        Ok(Statement::CollectionRepeat {
            collection,
            body,
            line,
        })
    }

    fn parse_range_repeat(&mut self, line: usize) -> Result<Statement, LanguageError> {
        self.advance();
        let start = self.parse_expression(line, "ab")?;
        self.expect_ad(line)?;
        let end = self.parse_expression(line, "ad")?;
        let body = self.parse_loop_body(true, false)?;

        Ok(Statement::RangeRepeat {
            start,
            end,
            body,
            line,
        })
    }

    fn parse_loop_control(&mut self, is_continue: bool) -> Result<Statement, LanguageError> {
        let token = self.advance();
        let target = if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Prior)) {
            self.advance();
            LoopTarget::Prior
        } else {
            LoopTarget::Current
        };
        let required_depth = if target == LoopTarget::Prior { 2 } else { 1 };

        if self.loop_depth < required_depth {
            let keyword = if is_continue { "praeteri" } else { "exi" };
            return Err(LanguageError::new(
                token.line,
                if target == LoopTarget::Prior {
                    format!("{keyword} prior ansam superiorem requirit")
                } else {
                    format!("{keyword} extra ansam adhiberi non potest")
                },
            ));
        }

        Ok(if is_continue {
            Statement::Praeteri(target)
        } else {
            Statement::Exi(target)
        })
    }

    fn parse_loop_reference(&mut self, line: usize) -> Result<LoopReference, LanguageError> {
        let reference = if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Prior)) {
            self.advance();
            LoopReference::Prior
        } else {
            LoopReference::Current
        };
        let required_depth = if reference == LoopReference::Prior {
            2
        } else {
            1
        };

        if self.value_loop_depth < required_depth {
            return Err(LanguageError::new(
                line,
                if reference == LoopReference::Prior {
                    "Pars prior ansam superiorem cum valore requirit"
                } else {
                    "Pars extra iterationem cum valore adhiberi non potest"
                },
            ));
        }

        Ok(reference)
    }

    fn parse_index_reference(&mut self, line: usize) -> Result<LoopReference, LanguageError> {
        let reference = if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Prior)) {
            self.advance();
            LoopReference::Prior
        } else {
            LoopReference::Current
        };
        let required_depth = if reference == LoopReference::Prior {
            2
        } else {
            1
        };

        if self.collection_loop_depth < required_depth {
            return Err(LanguageError::new(
                line,
                if reference == LoopReference::Prior {
                    "Index prior ansam collectionis superiorem requirit"
                } else {
                    "Index extra iterationem collectionis adhiberi non potest"
                },
            ));
        }

        Ok(reference)
    }

    fn parse_loop_body(
        &mut self,
        provides_value: bool,
        provides_index: bool,
    ) -> Result<Vec<Statement>, LanguageError> {
        self.loop_depth += 1;
        if provides_value {
            self.value_loop_depth += 1;
        }
        if provides_index {
            self.collection_loop_depth += 1;
        }
        let body = self.parse_block(BlockMode::Finis);
        if provides_index {
            self.collection_loop_depth -= 1;
        }
        if provides_value {
            self.value_loop_depth -= 1;
        }
        self.loop_depth -= 1;
        let body = body?;
        self.consume_finis()?;
        Ok(body)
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

    fn parse_conditional_expression(&mut self, si: Token) -> Result<Expression, LanguageError> {
        let mut branches = Vec::new();
        let condition = self.parse_condition(si.line, "si")?;
        let value = self.parse_conditional_expression_value(si.line)?;
        branches.push(ConditionalExpressionBranch {
            condition,
            value,
            line: si.line,
        });

        loop {
            let Some(token) = self.peek().cloned() else {
                return Err(LanguageError::new(
                    si.line,
                    "Expressio conditionalis sine verbo 'finis' terminatur",
                ));
            };

            match token.kind {
                TokenKind::Sin => {
                    self.advance();
                    let condition = self.parse_condition(token.line, "sin")?;
                    let value = self.parse_conditional_expression_value(token.line)?;
                    branches.push(ConditionalExpressionBranch {
                        condition,
                        value,
                        line: token.line,
                    });
                }
                TokenKind::Alioquin => {
                    self.advance();
                    let value = self.parse_conditional_expression_value(token.line)?;
                    self.consume_finis()?;
                    return Ok(Expression::Conditional {
                        branches,
                        otherwise: Some(Box::new(value)),
                    });
                }
                TokenKind::Finis => {
                    self.advance();
                    return Ok(Expression::Conditional {
                        branches,
                        otherwise: None,
                    });
                }
                _ => {
                    return Err(LanguageError::new(
                        token.line,
                        "Expressio conditionalis 'sin', 'alioquin' aut 'finis' exspectat",
                    ));
                }
            }
        }
    }

    fn parse_conditional_expression_value(
        &mut self,
        branch_line: usize,
    ) -> Result<Expression, LanguageError> {
        let Some(token) = self.peek() else {
            return Err(LanguageError::new(
                branch_line,
                "Ramus expressionis conditionalis valorem exspectat",
            ));
        };
        if token.line <= branch_line {
            return Err(LanguageError::new(
                token.line,
                "Valor rami expressionis conditionalis in linea nova incipere debet",
            ));
        }

        let value = self.parse_expression(branch_line, "si")?;
        match self.peek().map(|token| &token.kind) {
            Some(TokenKind::Sin | TokenKind::Alioquin | TokenKind::Finis) => Ok(value),
            Some(_) => Err(LanguageError::new(
                self.peek().expect("signum modo inventum est").line,
                "Ramus expressionis conditionalis unam expressionem exspectat",
            )),
            None => Err(LanguageError::new(
                branch_line,
                "Expressio conditionalis sine verbo 'finis' terminatur",
            )),
        }
    }

    fn parse_assignment_expression(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let previous = self.conditional_expression_allowed;
        self.conditional_expression_allowed = true;
        let result = self.parse_expression(keyword_line, keyword);
        self.conditional_expression_allowed = previous;
        result
    }

    fn parse_condition(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        self.parse_expression(keyword_line, keyword)
    }

    fn parse_expression(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        self.parse_logical_or(keyword_line, keyword)
    }

    fn parse_logical_or(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let mut expression = self.parse_logical_xor(keyword_line, keyword)?;

        while matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Vel)) {
            self.advance();
            let right = self.parse_logical_xor(keyword_line, "vel")?;
            expression = Expression::Logical {
                left: Box::new(expression),
                operator: LogicalOperator::Or,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    fn parse_logical_xor(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let mut expression = self.parse_logical_and(keyword_line, keyword)?;

        while matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Aut)) {
            self.advance();
            let right = self.parse_logical_and(keyword_line, "aut")?;
            expression = Expression::Logical {
                left: Box::new(expression),
                operator: LogicalOperator::Xor,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    fn parse_logical_and(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let mut expression = self.parse_comparison(keyword_line, keyword)?;

        while matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Et)) {
            self.advance();
            let right = self.parse_comparison(keyword_line, "et")?;
            expression = Expression::Logical {
                left: Box::new(expression),
                operator: LogicalOperator::And,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    fn parse_comparison(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let left = self.parse_additive(keyword_line, keyword)?;

        let operator = match self.peek().map(|token| &token.kind) {
            Some(TokenKind::GreaterThan) => Some(ComparisonOperator::GreaterThan),
            Some(TokenKind::GreaterThanOrEqual) => Some(ComparisonOperator::GreaterThanOrEqual),
            Some(TokenKind::LessThan) => Some(ComparisonOperator::LessThan),
            Some(TokenKind::LessThanOrEqual) => Some(ComparisonOperator::LessThanOrEqual),
            Some(TokenKind::Inaequalis) => Some(ComparisonOperator::NotEqual),
            Some(TokenKind::Aequalis) => Some(ComparisonOperator::Equal),
            Some(TokenKind::In) => Some(ComparisonOperator::In),
            _ => None,
        };

        let Some(operator) = operator else {
            return Ok(left);
        };

        self.advance();
        let right = self.parse_additive(keyword_line, keyword)?;
        Ok(Expression::Comparison {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    fn parse_additive(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let mut expression = self.parse_multiplicative(keyword_line, keyword)?;

        loop {
            let operator = match self.peek().map(|token| &token.kind) {
                Some(TokenKind::Plus) => ArithmeticOperator::Add,
                Some(TokenKind::Minus) => ArithmeticOperator::Subtract,
                _ => break,
            };
            self.advance();
            let operator_name = match operator {
                ArithmeticOperator::Add => "+",
                ArithmeticOperator::Subtract => "-",
                ArithmeticOperator::Multiply | ArithmeticOperator::Divide => unreachable!(),
            };
            let right = self.parse_multiplicative(keyword_line, operator_name)?;
            expression = Expression::Arithmetic {
                left: Box::new(expression),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    fn parse_multiplicative(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let mut expression = self.parse_unary(keyword_line, keyword)?;

        loop {
            let operator = match self.peek().map(|token| &token.kind) {
                Some(TokenKind::Star) => ArithmeticOperator::Multiply,
                Some(TokenKind::Slash) => ArithmeticOperator::Divide,
                _ => break,
            };
            self.advance();
            let operator_name = match operator {
                ArithmeticOperator::Multiply => "*",
                ArithmeticOperator::Divide => "/",
                ArithmeticOperator::Add | ArithmeticOperator::Subtract => unreachable!(),
            };
            let right = self.parse_unary(keyword_line, operator_name)?;
            expression = Expression::Arithmetic {
                left: Box::new(expression),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expression)
    }

    fn parse_unary(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        match self.peek().map(|token| &token.kind) {
            Some(TokenKind::Non) => {
                self.advance();
                Ok(Expression::Not(Box::new(
                    self.parse_unary(keyword_line, "non")?,
                )))
            }
            Some(TokenKind::Minus) => {
                self.advance();
                Ok(Expression::Negate(Box::new(
                    self.parse_unary(keyword_line, "-")?,
                )))
            }
            _ => self.parse_primary(keyword_line, keyword),
        }
    }

    fn parse_primary(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let token = self.advance_option().ok_or_else(|| {
            LanguageError::new(
                keyword_line,
                format!("Expressio post '{keyword}' exspectatur"),
            )
        })?;

        match token.kind {
            TokenKind::Identifier(name) => Ok(Expression::Reference(name)),
            TokenKind::Pars => Ok(Expression::Pars(self.parse_loop_reference(token.line)?)),
            TokenKind::Index => Ok(Expression::Index(self.parse_index_reference(token.line)?)),
            TokenKind::Number(number) => Ok(Expression::Literal(Value::Numerus(number))),
            TokenKind::String(text) => Ok(Expression::Literal(Value::Textus(text))),
            TokenKind::Verum => Ok(Expression::Literal(Value::Veritas(true))),
            TokenKind::Falsum => Ok(Expression::Literal(Value::Veritas(false))),
            TokenKind::Nihil => Ok(Expression::Literal(Value::Nihil)),
            TokenKind::Si if self.conditional_expression_allowed => {
                self.parse_conditional_expression(token)
            }
            TokenKind::LeftParen => {
                let expression = self.parse_expression(token.line, "(")?;
                match self.advance_option() {
                    Some(Token {
                        kind: TokenKind::RightParen,
                        ..
                    }) => Ok(expression),
                    Some(token) => Err(LanguageError::new(
                        token.line,
                        "Parenthesis claudens ')' exspectatur",
                    )),
                    None => Err(LanguageError::new(
                        token.line,
                        "Parenthesis claudens ')' exspectatur",
                    )),
                }
            }
            _ => Err(LanguageError::new(
                token.line,
                format!("Expressio post '{keyword}' invalida est"),
            )),
        }
    }

    fn parse_declaration(&mut self) -> Result<Statement, LanguageError> {
        let name_token = self.advance();
        let TokenKind::Identifier(name) = name_token.kind else {
            unreachable!("parse_declaration tantum nominibus vocatur");
        };

        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Sint)) {
            self.advance();
            if matches!(
                self.peek(),
                Some(Token {
                    kind: TokenKind::Repete,
                    line,
                }) if *line == name_token.line
            ) {
                return self.parse_collecting_repeat(name, true, name_token.line);
            }
            return self.parse_collection_declaration(name, name_token.line);
        }

        let explicit_type = match self.advance_option() {
            Some(Token {
                kind: TokenKind::Sit,
                ..
            }) => None,
            Some(Token {
                kind: TokenKind::Fit,
                ..
            }) => {
                let value = self.parse_assignment_expression(name_token.line, "fit")?;
                return Ok(Statement::Assignment {
                    name,
                    value,
                    number: GrammaticalNumber::Singular,
                    line: name_token.line,
                });
            }
            Some(Token {
                kind: TokenKind::Fiunt,
                ..
            }) => {
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: TokenKind::Repete,
                        line,
                    }) if *line == name_token.line
                ) {
                    return self.parse_collecting_repeat(name, false, name_token.line);
                }
                let value = self.parse_collection_initializer(&name, name_token.line)?;
                return Ok(Statement::Assignment {
                    name,
                    value,
                    number: GrammaticalNumber::Plural,
                    line: name_token.line,
                });
            }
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
                        "Declaratio {name} verbum 'sit' aut adnotationem generis explicitam exspectat"
                    ),
                ));
            }
            None => {
                return Err(LanguageError::new(
                    name_token.line,
                    format!("Declaratio {name} verbum 'sit' aut adnotationem generis exspectat"),
                ));
            }
        };

        if explicit_type.is_some() {
            self.expect_declaration_verb(&name)?;
        }

        let initializer_line = self.peek().map_or(name_token.line, |token| token.line);
        let initializer = self.parse_assignment_expression(name_token.line, "sit")?;

        let mut expected_runtime_type = None;
        if let Some((expected_type, type_line)) = explicit_type {
            if expected_type == DataType::Nihil {
                return Err(LanguageError::new(
                    type_line,
                    "nihil ut genus variabilis ordinariae non licet",
                ));
            }

            if let Expression::Literal(value) = &initializer {
                let actual_type = value.data_type();
                if expected_type != actual_type && actual_type != DataType::Nihil {
                    return Err(LanguageError::new(
                        initializer_line,
                        format!(
                            "Conflictus generis in {name}: genus '{}' valorem eiusdem generis requirit, sed genus '{}' inventum est",
                            expected_type.name(),
                            actual_type.name(),
                        ),
                    ));
                }
            }
            expected_runtime_type = Some(expected_type);
        }

        Ok(Statement::Declaration {
            name,
            initializer,
            expected_type: expected_runtime_type,
            number: GrammaticalNumber::Singular,
            line: name_token.line,
        })
    }

    fn parse_collecting_repeat(
        &mut self,
        name: String,
        declare: bool,
        line: usize,
    ) -> Result<Statement, LanguageError> {
        let repeat = self.advance();
        debug_assert!(matches!(repeat.kind, TokenKind::Repete));

        let (source, provides_value, provides_index) =
            if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Per)) {
                self.advance();
                let collection = self.parse_expression(line, "per")?;
                (RepeatSource::Collection(collection), true, true)
            } else if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Ab)) {
                self.advance();
                let start = self.parse_expression(line, "ab")?;
                self.expect_ad(line)?;
                let end = self.parse_expression(line, "ad")?;
                (RepeatSource::Range { start, end }, true, false)
            } else {
                let count_token = self.advance_option().ok_or_else(|| {
                    LanguageError::new(line, "repete numerum repetitionum exspectat")
                })?;
                let count = match count_token.kind {
                    TokenKind::Number(number)
                        if number >= 0.0
                            && number.fract() == 0.0
                            && number <= usize::MAX as f64 =>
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
                (RepeatSource::Count(count), false, false)
            };

        let (body, value) =
            self.parse_collecting_loop_body(provides_value, provides_index, line)?;
        Ok(Statement::Collect {
            name,
            declare,
            source,
            body,
            value,
            line,
        })
    }

    fn parse_collecting_loop_body(
        &mut self,
        provides_value: bool,
        provides_index: bool,
        line: usize,
    ) -> Result<(Vec<Statement>, Expression), LanguageError> {
        self.loop_depth += 1;
        if provides_value {
            self.value_loop_depth += 1;
        }
        if provides_index {
            self.collection_loop_depth += 1;
        }

        let result = self.parse_collecting_body(line);

        if provides_index {
            self.collection_loop_depth -= 1;
        }
        if provides_value {
            self.value_loop_depth -= 1;
        }
        self.loop_depth -= 1;
        result
    }

    fn parse_collecting_body(
        &mut self,
        line: usize,
    ) -> Result<(Vec<Statement>, Expression), LanguageError> {
        let mut statements = Vec::new();

        loop {
            let Some(token) = self.peek() else {
                return Err(LanguageError::new(
                    line,
                    "Collectio ex repete sine verbo 'finis' terminatur",
                ));
            };

            match &token.kind {
                TokenKind::Scribe => statements.push(self.parse_scribe()?),
                TokenKind::Repete => statements.push(self.parse_repeat()?),
                TokenKind::Adde => statements.push(self.parse_add()?),
                TokenKind::Praeteri => statements.push(self.parse_loop_control(true)?),
                TokenKind::Exi => statements.push(self.parse_loop_control(false)?),
                TokenKind::Si => statements.push(self.parse_conditional()?),
                TokenKind::Identifier(_) if self.identifier_starts_statement() => {
                    statements.push(self.parse_declaration()?)
                }
                TokenKind::Finis => {
                    return Err(LanguageError::new(
                        token.line,
                        "Collectio ex repete expressionem pro elemento exspectat",
                    ));
                }
                TokenKind::Sin | TokenKind::Alioquin => {
                    return Err(LanguageError::new(
                        token.line,
                        "sin aut alioquin extra condicionem non licet",
                    ));
                }
                TokenKind::Prior => {
                    return Err(LanguageError::new(
                        token.line,
                        "prior sine Pars, Index, exi aut praeteri adhiberi non potest",
                    ));
                }
                _ => {
                    let value = self.parse_expression(token.line, "repete")?;
                    self.consume_finis()?;
                    return Ok((statements, value));
                }
            }
        }
    }

    fn identifier_starts_statement(&self) -> bool {
        let Some(identifier) = self.peek() else {
            return false;
        };
        self.tokens.get(self.position + 1).is_some_and(|token| {
            token.line == identifier.line
                && matches!(
                    token.kind,
                    TokenKind::Sit
                        | TokenKind::Sint
                        | TokenKind::Fit
                        | TokenKind::Fiunt
                        | TokenKind::Numerus
                        | TokenKind::Textus
                        | TokenKind::Veritas
                        | TokenKind::Nihil
                )
        })
    }

    fn parse_collection_declaration(
        &mut self,
        name: String,
        line: usize,
    ) -> Result<Statement, LanguageError> {
        let initializer = self.parse_collection_initializer(&name, line)?;

        Ok(Statement::Declaration {
            name,
            initializer,
            expected_type: None,
            number: GrammaticalNumber::Plural,
            line,
        })
    }

    fn parse_collection_initializer(
        &mut self,
        name: &str,
        line: usize,
    ) -> Result<Expression, LanguageError> {
        let mut elements = Vec::new();

        while self.peek().is_some_and(|token| token.line == line) {
            let element = self.parse_expression(line, name)?;
            elements.push(element);
        }

        Ok(Expression::Collection(elements))
    }

    fn expect_ad(&mut self, line: usize) -> Result<(), LanguageError> {
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Ad,
                ..
            }) => Ok(()),
            Some(token) => Err(LanguageError::new(
                token.line,
                "Verbum 'ad' post termino initiali exspectatur",
            )),
            None => Err(LanguageError::new(
                line,
                "Verbum 'ad' post termino initiali exspectatur",
            )),
        }
    }

    fn expect_declaration_verb(&mut self, name: &str) -> Result<(), LanguageError> {
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Sit,
                ..
            }) => Ok(()),
            Some(token) => Err(LanguageError::new(
                token.line,
                format!("Declaratio {name} verbum 'sit' statim ante valorem exspectat"),
            )),
            None => Err(LanguageError::new(
                self.tokens.last().map_or(1, |token| token.line),
                format!("Declaratio {name} verbum 'sit' statim ante valorem exspectat"),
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
