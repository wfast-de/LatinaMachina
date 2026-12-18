use crate::{
    ArithmeticOperator, CollectExpression, ComparisonOperator, ConditionalBranch,
    ConditionalExpressionBranch, DataType, Expression, FunctionParameter, GrammaticalNumber,
    Initializer, InvocationArgument, LanguageError, LogicalOperator, LoopReference, LoopTarget,
    RepeatSource, Statement, Value,
    lexer::{Token, TokenKind},
};

pub(crate) fn parse(tokens: Vec<Token>) -> Result<Vec<Statement>, LanguageError> {
    let mut parser = Parser {
        tokens,
        position: 0,
        context: ParseContext::default(),
    };
    parser.parse_block(BlockMode::Program)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockMode {
    Program,
    Indented,
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    context: ParseContext,
}

#[derive(Default)]
struct ParseContext {
    loops: Vec<LoopCapabilities>,
    expression: ExpressionContext,
    function_depth: usize,
    application: ApplicationContext,
}

struct LoopCapabilities {
    provides_value: bool,
    provides_index: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ExpressionContext {
    #[default]
    Regular,
    Assignment,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ApplicationContext {
    #[default]
    Regular,
    Reference,
    CollectionElement,
}

impl Parser {
    fn parse_block(&mut self, mode: BlockMode) -> Result<Vec<Statement>, LanguageError> {
        let mut statements = Vec::new();

        while let Some(token) = self.peek() {
            match &token.kind {
                TokenKind::Newline => {
                    self.advance();
                }
                TokenKind::Dedent if mode == BlockMode::Indented => return Ok(statements),
                TokenKind::Dedent => return Err(token.error("Indentatio inopinata finitur")),
                TokenKind::Indent => return Err(token.error("Indentatio inopinata incipit")),
                TokenKind::Sin => {
                    return Err(token.error("sin extra condicionem aut post alioquin non licet"));
                }
                TokenKind::Alioquin => {
                    return Err(
                        token.error("alioquin extra condicionem aut plus quam semel non licet")
                    );
                }
                TokenKind::Repete => statements.push(self.parse_repeat()?),
                TokenKind::Adde => statements.push(self.parse_add()?),
                TokenKind::Tolle => statements.push(self.parse_remove()?),
                TokenKind::Praeteri => statements.push(self.parse_loop_control(true)?),
                TokenKind::Exi => statements.push(self.parse_loop_control(false)?),
                TokenKind::Si => statements.push(self.parse_conditional()?),
                TokenKind::Identifier(_) if self.collection_element_assignment_starts_here() => {
                    statements.push(self.parse_collection_element_assignment()?)
                }
                TokenKind::Identifier(_) if self.identifier_starts_statement() => {
                    statements.push(self.parse_declaration()?)
                }
                TokenKind::Identifier(_) if self.reference_starts_invocation() => {
                    statements.push(self.parse_expression_statement()?)
                }
                TokenKind::Identifier(_) if self.context.function_depth > 0 => {
                    statements.push(self.parse_expression_statement()?)
                }
                TokenKind::Identifier(_) => statements.push(self.parse_declaration()?),
                TokenKind::FunctionIdentifier(name)
                    if self.lowercase_name_precedes_data_declaration() =>
                {
                    return Err(token.error(format!(
                        "Nomen dati {name} littera maiuscula incipere debet"
                    )));
                }
                TokenKind::FunctionIdentifier(name) if name == "dic" => {
                    statements.push(self.parse_dic_statement()?)
                }
                TokenKind::FunctionIdentifier(_) if self.function_starts_definition() => {
                    statements.push(self.parse_function_definition()?)
                }
                TokenKind::FunctionIdentifier(_) => {
                    statements.push(self.parse_expression_statement()?)
                }
                TokenKind::Redde => statements.push(self.parse_return()?),
                TokenKind::Pars if self.reference_starts_invocation() => {
                    statements.push(self.parse_expression_statement()?)
                }
                TokenKind::Pars => {
                    return Err(
                        token.error("Pars legi tantum potest neque declarari aut assignari")
                    );
                }
                TokenKind::Index => {
                    return Err(
                        token.error("Index legi tantum potest neque declarari aut assignari")
                    );
                }
                TokenKind::Prior => {
                    return Err(
                        token.error("prior sine Pars, exi aut praeteri adhiberi non potest")
                    );
                }
                _ if self.context.function_depth > 0 && self.expression_starts_here() => {
                    statements.push(self.parse_expression_statement()?)
                }
                _ => {
                    return Err(token.error("Praeceptum hoc loco exspectatur"));
                }
            }
        }

        if mode == BlockMode::Indented {
            let line = self.tokens.last().map_or(1, |token| token.line);
            return Err(LanguageError::new(
                line,
                "Grex indentatus abrupte terminatur",
            ));
        }

        Ok(statements)
    }

    fn parse_dic_statement(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let mut arguments = Vec::new();
        while self
            .peek()
            .is_some_and(|next| next.line == line && next.kind != TokenKind::Newline)
        {
            arguments.push(InvocationArgument {
                expression: self.parse_expression_with_application_context(
                    line,
                    "dic",
                    ApplicationContext::Reference,
                )?,
                invoke: false,
            });
        }
        if arguments.is_empty() {
            return Err(LanguageError::new(line, "dic unum argumentum exspectat"));
        }
        Ok(Statement::Expression {
            expression: Expression::Invocation {
                callee: Box::new(Expression::FunctionReference("dic".to_owned())),
                arguments,
                line,
            },
            line,
        })
    }

    fn parse_repeat(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let (source, provides_value, provides_index) = self.parse_repeat_source(line)?;
        let body = self.parse_loop_body(provides_value, provides_index)?;
        Ok(Statement::Repeat { source, body, line })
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
                return Err(token.error("adde verbum 'ad' post valorem exspectat"));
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
                return Err(token.error("adde nomen collectionis post 'ad' exspectat"));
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

    fn parse_remove(&mut self) -> Result<Statement, LanguageError> {
        let line = self.advance().line;
        let collection = match self.advance_option() {
            Some(Token {
                kind: TokenKind::Identifier(name),
                line: collection_line,
                ..
            }) if collection_line == line => name,
            Some(token) => {
                return Err(token.error("tolle nomen collectionis post se exspectat"));
            }
            None => {
                return Err(LanguageError::new(
                    line,
                    "tolle nomen collectionis post se exspectat",
                ));
            }
        };
        let index = self.parse_expression(line, "tolle")?;
        if self
            .peek()
            .is_some_and(|token| token.line == line && token.kind != TokenKind::Newline)
        {
            return Err(self
                .peek()
                .expect("signum inspectum adest")
                .error("tolle unum indicem exspectat"));
        }
        Ok(Statement::Remove {
            collection,
            index,
            line,
        })
    }

    fn parse_repeat_source(
        &mut self,
        line: usize,
    ) -> Result<(RepeatSource, bool, bool), LanguageError> {
        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Per)) {
            self.advance();
            let collection = self.parse_expression(line, "per")?;
            return Ok((RepeatSource::Collection(collection), true, true));
        }
        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Ab)) {
            self.advance();
            let start = self.parse_expression(line, "ab")?;
            self.expect_ad(line)?;
            let end = self.parse_expression(line, "ad")?;
            return Ok((RepeatSource::Range { start, end }, true, false));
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
                return Err(
                    count_token.error("repete numerum non negativum sine parte fracta exspectat")
                );
            }
            _ => {
                return Err(count_token.error("repete numerum exspectat"));
            }
        };
        Ok((RepeatSource::Count(count), false, false))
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

        if self.context.loops.len() < required_depth {
            let keyword = if is_continue { "praeteri" } else { "exi" };
            return Err(token.error(if target == LoopTarget::Prior {
                format!("{keyword} prior ansam superiorem requirit")
            } else {
                format!("{keyword} extra ansam adhiberi non potest")
            }));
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

        let value_loop_depth = self
            .context
            .loops
            .iter()
            .filter(|capabilities| capabilities.provides_value)
            .count();
        if value_loop_depth < required_depth {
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

        let collection_loop_depth = self
            .context
            .loops
            .iter()
            .filter(|capabilities| capabilities.provides_index)
            .count();
        if collection_loop_depth < required_depth {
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
        self.context.loops.push(LoopCapabilities {
            provides_value,
            provides_index,
        });
        let body = self.parse_indented_block();
        self.context.loops.pop();
        body
    }

    fn parse_conditional(&mut self) -> Result<Statement, LanguageError> {
        let si = self.advance();
        let mut branches = Vec::new();
        let condition = self.parse_condition(si.line, "si")?;
        let body = self.parse_indented_block()?;
        branches.push(ConditionalBranch {
            condition,
            body,
            line: si.line,
        });

        while let Some(token) = self.peek().cloned() {
            match token.kind {
                TokenKind::Sin => {
                    self.advance();
                    let condition = self.parse_condition(token.line, "sin")?;
                    let body = self.parse_indented_block()?;
                    branches.push(ConditionalBranch {
                        condition,
                        body,
                        line: token.line,
                    });
                }
                TokenKind::Alioquin => {
                    self.advance();
                    let otherwise = self.parse_indented_block()?;
                    return Ok(Statement::Conditional {
                        branches,
                        otherwise: Some(otherwise),
                    });
                }
                _ => break,
            }
        }

        Ok(Statement::Conditional {
            branches,
            otherwise: None,
        })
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

        while let Some(token) = self.peek().cloned() {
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
                    return Ok(Expression::Conditional {
                        branches,
                        otherwise: Some(Box::new(value)),
                    });
                }
                _ => break,
            }
        }

        Ok(Expression::Conditional {
            branches,
            otherwise: None,
        })
    }

    fn parse_conditional_expression_value(
        &mut self,
        branch_line: usize,
    ) -> Result<Expression, LanguageError> {
        let Some(token) = self.peek().cloned() else {
            return Err(LanguageError::new(
                branch_line,
                "Ramus expressionis conditionalis valorem exspectat",
            ));
        };

        if token.kind == TokenKind::Newline {
            self.advance();
            match self.advance_option() {
                Some(Token {
                    kind: TokenKind::Indent,
                    ..
                }) => {}
                Some(token) => {
                    return Err(token.error("Ramus expressionis conditionalis indentari debet"));
                }
                None => {
                    return Err(LanguageError::new(
                        branch_line,
                        "Ramus expressionis conditionalis valorem exspectat",
                    ));
                }
            }

            let value = self.parse_expression(branch_line, "si")?;
            while matches!(
                self.peek().map(|token| &token.kind),
                Some(TokenKind::Newline)
            ) {
                self.advance();
            }
            match self.advance_option() {
                Some(Token {
                    kind: TokenKind::Dedent,
                    ..
                }) => return Ok(value),
                Some(token) => {
                    return Err(
                        token.error("Ramus expressionis conditionalis unam expressionem exspectat")
                    );
                }
                None => {
                    return Err(LanguageError::new(
                        branch_line,
                        "Ramus expressionis conditionalis abrupte terminatur",
                    ));
                }
            }
        }

        if matches!(token.kind, TokenKind::Indent | TokenKind::Dedent) {
            return Err(token.error("Ramus expressionis conditionalis valorem exspectat"));
        }

        self.parse_expression(branch_line, "si")
    }

    fn parse_assignment_expression(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let previous = self.context.expression;
        self.context.expression = ExpressionContext::Assignment;
        let result = self.parse_expression(keyword_line, keyword);
        self.context.expression = previous;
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

    fn parse_expression_with_application_context(
        &mut self,
        keyword_line: usize,
        keyword: &str,
        application: ApplicationContext,
    ) -> Result<Expression, LanguageError> {
        let previous = self.context.application;
        self.context.application = application;
        let result = self.parse_expression(keyword_line, keyword);
        self.context.application = previous;
        result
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
            _ => self.parse_application(keyword_line, keyword),
        }
    }

    fn parse_application(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        let callee = self.parse_primary(keyword_line, keyword)?;
        let line = self.tokens[self.position.saturating_sub(1)].line;
        let explicit = if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Cum)) {
            self.advance();
            true
        } else {
            false
        };

        let can_be_called = matches!(
            callee,
            Expression::FunctionReference(_) | Expression::Reference(_) | Expression::Pars(_)
        );
        if !explicit && !can_be_called {
            return Ok(callee);
        }

        if !explicit {
            match self.context.application {
                ApplicationContext::Reference => return Ok(callee),
                ApplicationContext::CollectionElement => {
                    return if matches!(callee, Expression::FunctionReference(_)) {
                        Ok(Expression::Invocation {
                            callee: Box::new(callee),
                            arguments: Vec::new(),
                            line,
                        })
                    } else {
                        Ok(callee)
                    };
                }
                ApplicationContext::Regular => {}
            }
        }

        let accepts_leading_unary_argument = matches!(callee, Expression::FunctionReference(_));
        let mut arguments = Vec::new();
        while self.peek().is_some_and(|next| {
            next.line == line
                && (Self::token_starts_call_argument(&next.kind)
                    || (arguments.is_empty()
                        && accepts_leading_unary_argument
                        && matches!(next.kind, TokenKind::Minus | TokenKind::Non)))
        }) {
            let expression = self.parse_argument_unary(line, keyword)?;
            let invoke = if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Cum)) {
                self.advance();
                true
            } else {
                false
            };
            arguments.push(InvocationArgument { expression, invoke });
        }

        let automatically_invoked = matches!(callee, Expression::FunctionReference(_));
        if explicit || !arguments.is_empty() || automatically_invoked {
            Ok(Expression::Invocation {
                callee: Box::new(callee),
                arguments,
                line,
            })
        } else {
            Ok(callee)
        }
    }

    fn parse_argument_unary(
        &mut self,
        keyword_line: usize,
        keyword: &str,
    ) -> Result<Expression, LanguageError> {
        match self.peek().map(|token| &token.kind) {
            Some(TokenKind::Non) => {
                self.advance();
                Ok(Expression::Not(Box::new(
                    self.parse_argument_unary(keyword_line, "non")?,
                )))
            }
            Some(TokenKind::Minus) => {
                self.advance();
                Ok(Expression::Negate(Box::new(
                    self.parse_argument_unary(keyword_line, "-")?,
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
            TokenKind::FunctionIdentifier(function) => Ok(Expression::FunctionReference(function)),
            TokenKind::Pars => Ok(Expression::Pars(self.parse_loop_reference(token.line)?)),
            TokenKind::Index => Ok(Expression::Index(self.parse_index_reference(token.line)?)),
            TokenKind::Number(number) => Ok(Expression::Literal(Value::Numerus(number))),
            TokenKind::String(text) => Ok(Expression::Literal(Value::Textus(text))),
            TokenKind::Verum => Ok(Expression::Literal(Value::Veritas(true))),
            TokenKind::Falsum => Ok(Expression::Literal(Value::Veritas(false))),
            TokenKind::Nihil => Ok(Expression::Literal(Value::Nihil)),
            TokenKind::Si if self.context.expression == ExpressionContext::Assignment => {
                self.parse_conditional_expression(token)
            }
            TokenKind::LeftParen => {
                let expression = self.parse_expression_with_application_context(
                    token.line,
                    "(",
                    ApplicationContext::Regular,
                )?;
                match self.advance_option() {
                    Some(Token {
                        kind: TokenKind::RightParen,
                        ..
                    }) => Ok(expression),
                    Some(token) => Err(token.error("Parenthesis claudens ')' exspectatur")),
                    None => Err(LanguageError::new(
                        token.line,
                        "Parenthesis claudens ')' exspectatur",
                    )),
                }
            }
            _ => Err(token.error(format!("Expressio post '{keyword}' invalida est"))),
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
                    ..
                }) if *line == name_token.line
            ) {
                let initializer = self.parse_collecting_repeat(name_token.line)?;
                return Ok(Statement::Declaration {
                    name,
                    initializer,
                    expected_type: None,
                    number: GrammaticalNumber::Plural,
                    line: name_token.line,
                });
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
                let expression = self.parse_assignment_expression(name_token.line, "fit")?;
                return Ok(Statement::Assignment {
                    name,
                    initializer: Initializer::Expression(expression),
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
                        ..
                    }) if *line == name_token.line
                ) {
                    let initializer = self.parse_collecting_repeat(name_token.line)?;
                    return Ok(Statement::Assignment {
                        name,
                        initializer,
                        number: GrammaticalNumber::Plural,
                        line: name_token.line,
                    });
                }
                let expression = self.parse_collection_initializer(&name, name_token.line)?;
                return Ok(Statement::Assignment {
                    name,
                    initializer: Initializer::Expression(expression),
                    number: GrammaticalNumber::Plural,
                    line: name_token.line,
                });
            }
            Some(Token {
                kind: TokenKind::Numerus,
                line,
                ..
            }) => Some((DataType::Numerus, line)),
            Some(Token {
                kind: TokenKind::Textus,
                line,
                ..
            }) => Some((DataType::Textus, line)),
            Some(Token {
                kind: TokenKind::Veritas,
                line,
                ..
            }) => Some((DataType::Veritas, line)),
            Some(Token {
                kind: TokenKind::Functio,
                line,
                ..
            }) => Some((DataType::Functio, line)),
            Some(Token {
                kind: TokenKind::Nihil,
                line,
                ..
            }) => Some((DataType::Nihil, line)),
            Some(token) => {
                if let TokenKind::FunctionIdentifier(word) = &token.kind {
                    return Err(token.error(format!("Verbum reservatum ignotum: {word}")));
                }
                return Err(token.error(format!(
                    "Declaratio {name} verbum 'sit' aut adnotationem generis explicitam exspectat"
                )));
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
            initializer: Initializer::Expression(initializer),
            expected_type: expected_runtime_type,
            number: GrammaticalNumber::Singular,
            line: name_token.line,
        })
    }

    fn parse_collection_element_assignment(&mut self) -> Result<Statement, LanguageError> {
        let collection_token = self.advance();
        let TokenKind::Identifier(collection) = collection_token.kind else {
            unreachable!("mutatio elementi nomen collectionis requirit");
        };
        let index = self.parse_expression(collection_token.line, &collection)?;

        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Fit,
                line,
                ..
            }) if line == collection_token.line => {}
            Some(token) => {
                return Err(token.error("Mutatio elementi verbum 'fit' post indicem exspectat"));
            }
            None => {
                return Err(LanguageError::new(
                    collection_token.line,
                    "Mutatio elementi verbum 'fit' post indicem exspectat",
                ));
            }
        }

        let value = self.parse_assignment_expression(collection_token.line, "fit")?;
        Ok(Statement::CollectionElementAssignment {
            collection,
            index,
            value,
            line: collection_token.line,
        })
    }

    fn parse_function_definition(&mut self) -> Result<Statement, LanguageError> {
        let name_token = self.advance();
        let TokenKind::FunctionIdentifier(name) = name_token.kind else {
            unreachable!("definitio functionis nomen minusculum requirit");
        };

        let parameters =
            if matches!(
                self.peek().map(|token| &token.kind),
                Some(
                    TokenKind::Newline
                        | TokenKind::Numerum
                        | TokenKind::Textum
                        | TokenKind::Veritatem
                        | TokenKind::Collectionem
                        | TokenKind::Functionem
                )
            ) || matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Nihil))
            {
                None
            } else {
                let mut parameters = Vec::new();
                loop {
                    let parameter_token = self.advance_option().ok_or_else(|| {
                        LanguageError::new(
                            name_token.line,
                            format!("Functio {name} parametrum aut 'accipit' exspectat"),
                        )
                    })?;
                    let TokenKind::Identifier(parameter_name) = &parameter_token.kind else {
                        return Err(parameter_token.error(format!(
                            "Functio {name} nomen parametri littera maiuscula exspectat"
                        )));
                    };
                    let parameter_name = parameter_name.clone();
                    if parameters
                        .iter()
                        .any(|parameter: &FunctionParameter| parameter.name == parameter_name)
                    {
                        return Err(parameter_token.error(format!(
                            "Parameter {parameter_name} in functione {name} iteratur"
                        )));
                    }
                    let expected_type = self.parse_optional_parameter_type();
                    parameters.push(FunctionParameter {
                        name: parameter_name,
                        expected_type,
                    });

                    match self.peek().map(|token| &token.kind) {
                        Some(TokenKind::Et) => {
                            self.advance();
                        }
                        Some(TokenKind::Accipit) => {
                            self.advance();
                            break;
                        }
                        Some(_) => {
                            return Err(self
                                .peek()
                                .expect("signum inspectum adest")
                                .error("'et' aut 'accipit' post parametro exspectatur"));
                        }
                        None => {
                            return Err(LanguageError::new(
                                name_token.line,
                                "'accipit' post parametrorum indice exspectatur",
                            ));
                        }
                    }
                }
                Some(parameters)
            };

        let expected_return_type =
            if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Et)) {
                self.advance();
                Some(self.parse_return_type(&name, name_token.line)?)
            } else if matches!(
                self.peek().map(|token| &token.kind),
                Some(
                    TokenKind::Numerum
                        | TokenKind::Textum
                        | TokenKind::Veritatem
                        | TokenKind::Collectionem
                        | TokenKind::Functionem
                        | TokenKind::Nihil
                )
            ) {
                Some(self.parse_return_type(&name, name_token.line)?)
            } else {
                None
            };

        self.context.function_depth += 1;
        let body_result = self.parse_indented_block();
        self.context.function_depth -= 1;
        let body = body_result?;
        if body.is_empty() {
            return Err(LanguageError::new(
                name_token.line,
                format!("Functio {name} corpus non vacuum requirit"),
            ));
        }

        Ok(Statement::FunctionDefinition {
            name,
            parameters,
            expected_return_type,
            body,
            line: name_token.line,
        })
    }

    fn parse_optional_parameter_type(&mut self) -> Option<DataType> {
        let data_type = match self.peek().map(|token| &token.kind) {
            Some(TokenKind::Numerus) => DataType::Numerus,
            Some(TokenKind::Textus) => DataType::Textus,
            Some(TokenKind::Veritas) => DataType::Veritas,
            Some(TokenKind::Collectio) => DataType::Collectio,
            Some(TokenKind::Functio) => DataType::Functio,
            _ => return None,
        };
        self.advance();
        Some(data_type)
    }

    fn parse_return_type(&mut self, name: &str, line: usize) -> Result<DataType, LanguageError> {
        let token = self
            .advance_option()
            .ok_or_else(|| LanguageError::new(line, "Genus reditus exspectatur"))?;
        let data_type = match token.kind {
            TokenKind::Numerum => DataType::Numerus,
            TokenKind::Textum => DataType::Textus,
            TokenKind::Veritatem => DataType::Veritas,
            TokenKind::Collectionem => DataType::Collectio,
            TokenKind::Functionem => DataType::Functio,
            TokenKind::Nihil => DataType::Nihil,
            _ => return Err(token.error("Genus reditus ante 'reddit' exspectatur")),
        };
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Reddit,
                ..
            }) => Ok(data_type),
            Some(token) => Err(token.error(format!(
                "Functio {name} verbum 'reddit' post genere reditus exspectat"
            ))),
            None => Err(LanguageError::new(
                line,
                format!("Functio {name} verbum 'reddit' exspectat"),
            )),
        }
    }

    fn parse_return(&mut self) -> Result<Statement, LanguageError> {
        let token = self.advance();
        if self.context.function_depth == 0 {
            return Err(token.error("redde extra functionem adhiberi non potest"));
        }
        let expression = self.parse_expression(token.line, "redde")?;
        Ok(Statement::Return {
            expression,
            line: token.line,
        })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, LanguageError> {
        let line = self.peek().map_or(1, |token| token.line);
        let expression = self.parse_expression(line, "functionem")?;
        if self
            .peek()
            .is_some_and(|token| token.line == line && token.kind != TokenKind::Newline)
        {
            return Err(self
                .peek()
                .expect("signum inspectum adest")
                .error("Finis expressionis aut linea nova exspectatur"));
        }
        Ok(Statement::Expression { expression, line })
    }

    fn parse_collecting_repeat(&mut self, line: usize) -> Result<Initializer, LanguageError> {
        let repeat = self.advance();
        debug_assert!(matches!(repeat.kind, TokenKind::Repete));

        let (source, provides_value, provides_index) = self.parse_repeat_source(line)?;

        let (body, value) =
            self.parse_collecting_loop_body(provides_value, provides_index, line)?;
        Ok(Initializer::Collect(CollectExpression {
            source,
            body,
            value,
            line,
        }))
    }

    fn parse_collecting_loop_body(
        &mut self,
        provides_value: bool,
        provides_index: bool,
        line: usize,
    ) -> Result<(Vec<Statement>, Expression), LanguageError> {
        self.consume_indented_block_start(line)?;
        self.context.loops.push(LoopCapabilities {
            provides_value,
            provides_index,
        });

        let result = self.parse_collecting_body(line);

        self.context.loops.pop();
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
                    "Collectio ex repete abrupte terminatur",
                ));
            };

            match &token.kind {
                TokenKind::Newline => {
                    self.advance();
                }
                TokenKind::FunctionIdentifier(name) if name == "dic" => {
                    statements.push(self.parse_dic_statement()?)
                }
                TokenKind::Repete => statements.push(self.parse_repeat()?),
                TokenKind::Adde => statements.push(self.parse_add()?),
                TokenKind::Tolle => statements.push(self.parse_remove()?),
                TokenKind::Praeteri => statements.push(self.parse_loop_control(true)?),
                TokenKind::Exi => statements.push(self.parse_loop_control(false)?),
                TokenKind::Si => statements.push(self.parse_conditional()?),
                TokenKind::Identifier(_) if self.collection_element_assignment_starts_here() => {
                    statements.push(self.parse_collection_element_assignment()?)
                }
                TokenKind::Identifier(_) if self.identifier_starts_statement() => {
                    statements.push(self.parse_declaration()?)
                }
                TokenKind::Dedent => {
                    return Err(
                        token.error("Collectio ex repete expressionem pro elemento exspectat")
                    );
                }
                TokenKind::Sin | TokenKind::Alioquin => {
                    return Err(token.error("sin aut alioquin extra condicionem non licet"));
                }
                TokenKind::Prior => {
                    return Err(
                        token.error("prior sine Pars, Index, exi aut praeteri adhiberi non potest")
                    );
                }
                _ => {
                    let expression_line = token.line;
                    let value = self.parse_expression(expression_line, "repete")?;
                    if self.peek().is_some_and(|next| {
                        next.line == expression_line && next.kind != TokenKind::Newline
                    }) {
                        return Err(self
                            .peek()
                            .expect("signum inspectum adest")
                            .error("Finis expressionis aut linea nova exspectatur"));
                    }
                    while matches!(
                        self.peek().map(|token| &token.kind),
                        Some(TokenKind::Newline)
                    ) {
                        self.advance();
                    }
                    if matches!(
                        self.peek().map(|token| &token.kind),
                        Some(TokenKind::Dedent)
                    ) {
                        self.advance();
                        return Ok((statements, value));
                    }
                    if self.peek().is_none() {
                        return Err(LanguageError::new(
                            line,
                            "Collectio ex repete abrupte terminatur",
                        ));
                    }
                    statements.push(Statement::Expression {
                        expression: value,
                        line: expression_line,
                    });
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
                        | TokenKind::Functio
                        | TokenKind::Nihil
                )
        })
    }

    fn collection_element_assignment_starts_here(&self) -> bool {
        let Some(identifier) = self.peek() else {
            return false;
        };
        self.tokens
            .iter()
            .skip(self.position + 1)
            .take_while(|token| token.line == identifier.line)
            .any(|token| token.kind == TokenKind::Fit)
            && !matches!(
                self.tokens.get(self.position + 1).map(|token| &token.kind),
                Some(TokenKind::Fit)
            )
    }

    fn reference_starts_invocation(&self) -> bool {
        let Some(reference) = self.peek() else {
            return false;
        };
        self.tokens.get(self.position + 1).is_some_and(|token| {
            token.line == reference.line
                && (token.kind == TokenKind::Cum
                    || (Self::token_starts_call_argument(&token.kind)
                        && !matches!(token.kind, TokenKind::FunctionIdentifier(_)))
                    || matches!(token.kind, TokenKind::Minus | TokenKind::Non))
        })
    }

    fn lowercase_name_precedes_data_declaration(&self) -> bool {
        let Some(name) = self.peek() else {
            return false;
        };
        self.tokens.get(self.position + 1).is_some_and(|token| {
            token.line == name.line
                && matches!(
                    token.kind,
                    TokenKind::Sit | TokenKind::Sint | TokenKind::Fit | TokenKind::Fiunt
                )
        })
    }

    fn function_starts_definition(&self) -> bool {
        let mut position = self.position;
        while let Some(token) = self.tokens.get(position) {
            if token.kind == TokenKind::Newline {
                return matches!(
                    self.tokens.get(position + 1).map(|token| &token.kind),
                    Some(TokenKind::Indent)
                );
            }
            position += 1;
        }
        false
    }

    fn expression_starts_here(&self) -> bool {
        self.peek()
            .is_some_and(|token| Self::token_starts_expression(&token.kind))
    }

    fn token_starts_expression(kind: &TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Identifier(_)
                | TokenKind::FunctionIdentifier(_)
                | TokenKind::Pars
                | TokenKind::Index
                | TokenKind::Number(_)
                | TokenKind::String(_)
                | TokenKind::Verum
                | TokenKind::Falsum
                | TokenKind::Nihil
                | TokenKind::Non
                | TokenKind::Minus
                | TokenKind::LeftParen
        )
    }

    fn token_starts_call_argument(kind: &TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Identifier(_)
                | TokenKind::FunctionIdentifier(_)
                | TokenKind::Pars
                | TokenKind::Index
                | TokenKind::Number(_)
                | TokenKind::String(_)
                | TokenKind::Verum
                | TokenKind::Falsum
                | TokenKind::Nihil
                | TokenKind::LeftParen
        )
    }

    fn parse_collection_declaration(
        &mut self,
        name: String,
        line: usize,
    ) -> Result<Statement, LanguageError> {
        let initializer = self.parse_collection_initializer(&name, line)?;

        Ok(Statement::Declaration {
            name,
            initializer: Initializer::Expression(initializer),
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

        while self
            .peek()
            .is_some_and(|token| token.line == line && token.kind != TokenKind::Newline)
        {
            let element = self.parse_expression_with_application_context(
                line,
                name,
                ApplicationContext::CollectionElement,
            )?;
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
            Some(token) => {
                if let TokenKind::FunctionIdentifier(word) = &token.kind {
                    return Err(token.error(format!("Verbum reservatum ignotum: {word}")));
                }
                Err(token.error("Verbum 'ad' post termino initiali exspectatur"))
            }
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
            Some(token) => Err(token.error(format!(
                "Declaratio {name} verbum 'sit' statim ante valorem exspectat"
            ))),
            None => Err(LanguageError::new(
                self.tokens.last().map_or(1, |token| token.line),
                format!("Declaratio {name} verbum 'sit' statim ante valorem exspectat"),
            )),
        }
    }

    fn parse_indented_block(&mut self) -> Result<Vec<Statement>, LanguageError> {
        let line = self.peek().map_or(1, |token| token.line);
        self.consume_indented_block_start(line)?;

        let body = self.parse_block(BlockMode::Indented)?;
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Dedent,
                ..
            }) => Ok(body),
            Some(token) => Err(token.error("Terminus indentationis exspectatur")),
            None => Err(LanguageError::new(
                self.tokens.last().map_or(1, |token| token.line),
                "Terminus indentationis exspectatur",
            )),
        }
    }

    fn consume_indented_block_start(&mut self, line: usize) -> Result<(), LanguageError> {
        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Newline,
                ..
            }) => {}
            Some(token) => {
                return Err(token.error("Linea nova ante gregem indentatum exspectatur"));
            }
            None => return Err(LanguageError::new(line, "Grex indentatus exspectatur")),
        }

        match self.advance_option() {
            Some(Token {
                kind: TokenKind::Indent,
                ..
            }) => {}
            Some(token) => return Err(token.error("Grex indentari debet")),
            None => {
                return Err(LanguageError::new(line, "Grex indentatus exspectatur"));
            }
        }
        Ok(())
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
