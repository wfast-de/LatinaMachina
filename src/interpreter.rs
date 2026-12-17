use std::collections::{HashMap, hash_map::Entry};

use crate::{
    ArithmeticOperator, ComparisonOperator, DataType, Expression, GrammaticalNumber, LanguageError,
    LogicalOperator, LoopReference, LoopTarget, ScribeArgument, Statement, Value,
};

pub(crate) fn interpret(program: &[Statement]) -> Result<String, LanguageError> {
    let mut output = String::new();
    let mut data = Environment::new();
    let mut loop_values = Vec::new();
    let mut collection_indices = Vec::new();
    let control = execute(
        program,
        &mut output,
        &mut data,
        &mut loop_values,
        &mut collection_indices,
    )?;
    debug_assert_eq!(control, LoopControl::None);
    Ok(output)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopControl {
    None,
    Continue(usize),
    Break(usize),
}

struct Environment {
    scopes: Vec<HashMap<String, Value>>,
}

impl Environment {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    fn get(&self, name: &str) -> Option<&Value> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn get_mut(&mut self, name: &str) -> Option<&mut Value> {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
    }

    fn declare(&mut self, name: String, value: Value) -> bool {
        match self
            .scopes
            .last_mut()
            .expect("ambitus semper adest")
            .entry(name)
        {
            Entry::Vacant(entry) => {
                entry.insert(value);
                true
            }
            Entry::Occupied(_) => false,
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }
}

fn execute(
    statements: &[Statement],
    output: &mut String,
    data: &mut Environment,
    loop_values: &mut Vec<Value>,
    collection_indices: &mut Vec<usize>,
) -> Result<LoopControl, LanguageError> {
    for statement in statements {
        match statement {
            Statement::Scribe { argument, line } => {
                let value = match argument {
                    ScribeArgument::Text(text) => {
                        output.push_str(text);
                        None
                    }
                    ScribeArgument::Reference(name) => Some(
                        data.get(name)
                            .cloned()
                            .ok_or_else(|| undeclared_reference(*line, name))?,
                    ),
                    ScribeArgument::Pars(reference) => {
                        Some(loop_value(loop_values, *reference, *line)?)
                    }
                    ScribeArgument::Index(reference) => {
                        Some(collection_index(collection_indices, *reference, *line)?)
                    }
                    ScribeArgument::Expression(expression) => Some(evaluate_expression(
                        expression,
                        data,
                        loop_values,
                        collection_indices,
                        *line,
                    )?),
                };

                if let Some(value) = value {
                    append_value(output, &value, *line)?;
                }
                output.push('\n');
            }
            Statement::Repeat { count, body } => {
                for _ in 0..*count {
                    data.push_scope();
                    let result = execute(body, output, data, loop_values, collection_indices);
                    data.pop_scope();
                    match result? {
                        LoopControl::None => {}
                        LoopControl::Continue(1) => continue,
                        LoopControl::Break(1) => break,
                        LoopControl::Continue(distance) => {
                            return Ok(LoopControl::Continue(distance - 1));
                        }
                        LoopControl::Break(distance) => {
                            return Ok(LoopControl::Break(distance - 1));
                        }
                    }
                }
            }
            Statement::RangeRepeat {
                start,
                end,
                body,
                line,
            } => {
                let start =
                    evaluate_expression(start, data, loop_values, collection_indices, *line)?;
                let end = evaluate_expression(end, data, loop_values, collection_indices, *line)?;
                let Value::Numerus(start) = start else {
                    return Err(range_type_error(*line, "initialis", start.data_type()));
                };
                let Value::Numerus(end) = end else {
                    return Err(range_type_error(*line, "finalis", end.data_type()));
                };

                let mut current = start;
                while current <= end {
                    data.push_scope();
                    loop_values.push(Value::Numerus(current));
                    let result = execute(body, output, data, loop_values, collection_indices);
                    loop_values.pop();
                    data.pop_scope();
                    match result? {
                        LoopControl::None | LoopControl::Continue(1) => {}
                        LoopControl::Break(1) => break,
                        LoopControl::Continue(distance) => {
                            return Ok(LoopControl::Continue(distance - 1));
                        }
                        LoopControl::Break(distance) => {
                            return Ok(LoopControl::Break(distance - 1));
                        }
                    }

                    let next = current + 1.0;
                    if next <= current {
                        break;
                    }
                    current = next;
                }
            }
            Statement::CollectionRepeat {
                collection,
                body,
                line,
            } => {
                let collection =
                    evaluate_expression(collection, data, loop_values, collection_indices, *line)?;
                let Value::Collection(elements) = collection else {
                    return Err(LanguageError::new(
                        *line,
                        format!(
                            "repete per valorem iterabilem requirit, sed genus '{}' inventum est",
                            collection.data_type().name()
                        ),
                    ));
                };

                for (index, element) in elements.into_iter().enumerate() {
                    data.push_scope();
                    loop_values.push(element);
                    collection_indices.push(index);
                    let result = execute(body, output, data, loop_values, collection_indices);
                    collection_indices.pop();
                    loop_values.pop();
                    data.pop_scope();
                    match result? {
                        LoopControl::None => {}
                        LoopControl::Continue(1) => continue,
                        LoopControl::Break(1) => break,
                        LoopControl::Continue(distance) => {
                            return Ok(LoopControl::Continue(distance - 1));
                        }
                        LoopControl::Break(distance) => {
                            return Ok(LoopControl::Break(distance - 1));
                        }
                    }
                }
            }
            Statement::Add {
                value,
                collection,
                line,
            } => {
                let value =
                    evaluate_expression(value, data, loop_values, collection_indices, *line)?;
                let target = data
                    .get_mut(collection)
                    .ok_or_else(|| undeclared_reference(*line, collection))?;
                let actual_type = target.data_type();
                let Value::Collection(elements) = target else {
                    return Err(LanguageError::new(
                        *line,
                        format!(
                            "adde collectionem requirit, sed {collection} generis '{}' est",
                            actual_type.name()
                        ),
                    ));
                };
                elements.push(value);
            }
            Statement::Praeteri(target) => {
                return Ok(LoopControl::Continue(loop_target_distance(*target)));
            }
            Statement::Exi(target) => {
                return Ok(LoopControl::Break(loop_target_distance(*target)));
            }
            Statement::Declaration {
                name,
                initializer,
                expected_type,
                line,
            } => {
                let value =
                    evaluate_expression(initializer, data, loop_values, collection_indices, *line)?;
                if let Some(expected_type) = expected_type
                    && *expected_type != value.data_type()
                {
                    return Err(type_conflict(
                        *line,
                        name,
                        *expected_type,
                        value.data_type(),
                    ));
                }

                if !data.declare(name.clone(), value) {
                    return Err(LanguageError::new(
                        *line,
                        format!("{name} iam declarata est; 'fit' ad mutationem adhibe"),
                    ));
                }
            }
            Statement::Assignment {
                name,
                value,
                number,
                line,
            } => {
                let value =
                    evaluate_expression(value, data, loop_values, collection_indices, *line)?;
                let target = data
                    .get_mut(name)
                    .ok_or_else(|| undeclared_reference(*line, name))?;
                let expected_type = target.data_type();
                let actual_type = value.data_type();

                match number {
                    GrammaticalNumber::Singular if expected_type == DataType::Collectio => {
                        return Err(LanguageError::new(
                            *line,
                            format!(
                                "'fit' datum singulare requirit, sed {name} collectio est; 'fiunt' adhibe"
                            ),
                        ));
                    }
                    GrammaticalNumber::Plural if expected_type != DataType::Collectio => {
                        return Err(LanguageError::new(
                            *line,
                            format!(
                                "'fiunt' collectionem requirit, sed {name} generis '{}' est; 'fit' adhibe",
                                expected_type.name()
                            ),
                        ));
                    }
                    GrammaticalNumber::Singular | GrammaticalNumber::Plural => {}
                }

                if expected_type != actual_type {
                    return Err(type_conflict(*line, name, expected_type, actual_type));
                }
                *target = value;
            }
            Statement::Conditional {
                branches,
                otherwise,
            } => {
                let mut branch_executed = false;
                for branch in branches {
                    if evaluate_condition(
                        &branch.condition,
                        data,
                        loop_values,
                        collection_indices,
                        branch.line,
                    )? {
                        let control =
                            execute(&branch.body, output, data, loop_values, collection_indices)?;
                        if control != LoopControl::None {
                            return Ok(control);
                        }
                        branch_executed = true;
                        break;
                    }
                }

                if !branch_executed && let Some(body) = otherwise {
                    let control = execute(body, output, data, loop_values, collection_indices)?;
                    if control != LoopControl::None {
                        return Ok(control);
                    }
                }
            }
        }
    }

    Ok(LoopControl::None)
}

fn evaluate_condition(
    expression: &Expression,
    data: &Environment,
    loop_values: &[Value],
    collection_indices: &[usize],
    line: usize,
) -> Result<bool, LanguageError> {
    let value = evaluate_expression(expression, data, loop_values, collection_indices, line)?;
    match value {
        Value::Veritas(value) => Ok(value),
        other => Err(LanguageError::new(
            line,
            format!(
                "Conditio generis 'veritas' esse debet, sed genus '{}' inventum est",
                other.data_type().name()
            ),
        )),
    }
}

fn evaluate_expression(
    expression: &Expression,
    data: &Environment,
    loop_values: &[Value],
    collection_indices: &[usize],
    line: usize,
) -> Result<Value, LanguageError> {
    match expression {
        Expression::Literal(value) => Ok(value.clone()),
        Expression::Reference(name) => data
            .get(name)
            .cloned()
            .ok_or_else(|| undeclared_reference(line, name)),
        Expression::Pars(reference) => loop_value(loop_values, *reference, line),
        Expression::Index(reference) => collection_index(collection_indices, *reference, line),
        Expression::Collection(elements) => {
            let mut values = Vec::with_capacity(elements.len());
            for element in elements {
                values.push(evaluate_expression(
                    element,
                    data,
                    loop_values,
                    collection_indices,
                    line,
                )?);
            }
            Ok(Value::Collection(values))
        }
        Expression::Comparison {
            left,
            operator,
            right,
        } => {
            let left = evaluate_expression(left, data, loop_values, collection_indices, line)?;
            let right = evaluate_expression(right, data, loop_values, collection_indices, line)?;
            let result = match operator {
                ComparisonOperator::Equal => values_equal(&left, &right, *operator, line)?,
                ComparisonOperator::NotEqual => !values_equal(&left, &right, *operator, line)?,
                ComparisonOperator::In => value_is_in_collection(&left, &right, line)?,
                ComparisonOperator::GreaterThan
                | ComparisonOperator::GreaterThanOrEqual
                | ComparisonOperator::LessThan
                | ComparisonOperator::LessThanOrEqual => {
                    let (Value::Numerus(left), Value::Numerus(right)) = (&left, &right) else {
                        return Err(LanguageError::new(
                            line,
                            format!(
                                "Comparatio '{}' numeros requirit, sed genera '{}' et '{}' inventa sunt",
                                comparison_symbol(*operator),
                                left.data_type().name(),
                                right.data_type().name(),
                            ),
                        ));
                    };

                    match operator {
                        ComparisonOperator::GreaterThan => left > right,
                        ComparisonOperator::GreaterThanOrEqual => left >= right,
                        ComparisonOperator::LessThan => left < right,
                        ComparisonOperator::LessThanOrEqual => left <= right,
                        ComparisonOperator::Equal
                        | ComparisonOperator::NotEqual
                        | ComparisonOperator::In => unreachable!(),
                    }
                }
            };
            Ok(Value::Veritas(result))
        }
        Expression::Logical {
            left,
            operator,
            right,
        } => {
            let left = evaluate_expression(left, data, loop_values, collection_indices, line)?;
            let Value::Veritas(left) = left else {
                return Err(logical_type_error(line, *operator, left.data_type()));
            };

            if (*operator == LogicalOperator::And && !left)
                || (*operator == LogicalOperator::Or && left)
            {
                return Ok(Value::Veritas(left));
            }

            let right = evaluate_expression(right, data, loop_values, collection_indices, line)?;
            let Value::Veritas(right) = right else {
                return Err(logical_type_error(line, *operator, right.data_type()));
            };

            let result = match operator {
                LogicalOperator::And => left && right,
                LogicalOperator::Or => left || right,
                LogicalOperator::Xor => left ^ right,
            };
            Ok(Value::Veritas(result))
        }
        Expression::Not(expression) => {
            let value =
                evaluate_expression(expression, data, loop_values, collection_indices, line)?;
            let Value::Veritas(value) = value else {
                return Err(LanguageError::new(
                    line,
                    format!(
                        "Operatio logica 'non' genus 'veritas' requirit, sed genus '{}' inventum est",
                        value.data_type().name()
                    ),
                ));
            };
            Ok(Value::Veritas(!value))
        }
        Expression::Arithmetic {
            left,
            operator,
            right,
        } => {
            let left = evaluate_expression(left, data, loop_values, collection_indices, line)?;
            let right = evaluate_expression(right, data, loop_values, collection_indices, line)?;
            let (Value::Numerus(left), Value::Numerus(right)) = (&left, &right) else {
                return Err(LanguageError::new(
                    line,
                    format!(
                        "Operatio arithmetica '{}' numeros requirit, sed genera '{}' et '{}' inventa sunt",
                        arithmetic_symbol(*operator),
                        left.data_type().name(),
                        right.data_type().name()
                    ),
                ));
            };

            if *operator == ArithmeticOperator::Divide && *right == 0.0 {
                return Err(LanguageError::new(line, "Divisio per zerum non licet"));
            }

            let result = match operator {
                ArithmeticOperator::Add => left + right,
                ArithmeticOperator::Subtract => left - right,
                ArithmeticOperator::Multiply => left * right,
                ArithmeticOperator::Divide => left / right,
            };
            if !result.is_finite() {
                return Err(LanguageError::new(
                    line,
                    format!(
                        "Effectus operationis '{}' numerus finitus non est",
                        arithmetic_symbol(*operator)
                    ),
                ));
            }
            Ok(Value::Numerus(result))
        }
        Expression::Negate(expression) => {
            let value =
                evaluate_expression(expression, data, loop_values, collection_indices, line)?;
            let Value::Numerus(value) = value else {
                return Err(LanguageError::new(
                    line,
                    format!(
                        "Signum '-' numerum requirit, sed genus '{}' inventum est",
                        value.data_type().name()
                    ),
                ));
            };
            Ok(Value::Numerus(-value))
        }
    }
}

fn arithmetic_symbol(operator: ArithmeticOperator) -> &'static str {
    match operator {
        ArithmeticOperator::Add => "+",
        ArithmeticOperator::Subtract => "-",
        ArithmeticOperator::Multiply => "*",
        ArithmeticOperator::Divide => "/",
    }
}

fn logical_type_error(line: usize, operator: LogicalOperator, actual: DataType) -> LanguageError {
    LanguageError::new(
        line,
        format!(
            "Operatio logica '{}' genus 'veritas' requirit, sed genus '{}' inventum est",
            logical_symbol(operator),
            actual.name()
        ),
    )
}

fn logical_symbol(operator: LogicalOperator) -> &'static str {
    match operator {
        LogicalOperator::And => "et",
        LogicalOperator::Or => "vel",
        LogicalOperator::Xor => "aut",
    }
}

fn loop_value(
    loop_values: &[Value],
    reference: LoopReference,
    line: usize,
) -> Result<Value, LanguageError> {
    let index = match reference {
        LoopReference::Current => loop_values.len().checked_sub(1),
        LoopReference::Prior => loop_values.len().checked_sub(2),
    };
    index
        .and_then(|index| loop_values.get(index))
        .cloned()
        .ok_or_else(|| {
            LanguageError::new(
                line,
                match reference {
                    LoopReference::Current => {
                        "Pars extra iterationem cum valore adhiberi non potest"
                    }
                    LoopReference::Prior => "Pars prior ansam superiorem cum valore requirit",
                },
            )
        })
}

fn collection_index(
    collection_indices: &[usize],
    reference: LoopReference,
    line: usize,
) -> Result<Value, LanguageError> {
    let position = match reference {
        LoopReference::Current => collection_indices.len().checked_sub(1),
        LoopReference::Prior => collection_indices.len().checked_sub(2),
    };
    position
        .and_then(|position| collection_indices.get(position))
        .map(|index| Value::Numerus(*index as f64))
        .ok_or_else(|| {
            LanguageError::new(
                line,
                match reference {
                    LoopReference::Current => {
                        "Index extra iterationem collectionis adhiberi non potest"
                    }
                    LoopReference::Prior => "Index prior ansam collectionis superiorem requirit",
                },
            )
        })
}

fn loop_target_distance(target: LoopTarget) -> usize {
    match target {
        LoopTarget::Current => 1,
        LoopTarget::Prior => 2,
    }
}

fn undeclared_reference(line: usize, name: &str) -> LanguageError {
    LanguageError::new(line, format!("Referentia dati {name} non declarata est"))
}

fn range_type_error(line: usize, boundary: &str, actual: DataType) -> LanguageError {
    LanguageError::new(
        line,
        format!(
            "Terminus {boundary} generis 'numerus' esse debet, sed genus '{}' inventum est",
            actual.name()
        ),
    )
}

fn type_conflict(line: usize, name: &str, expected: DataType, actual: DataType) -> LanguageError {
    LanguageError::new(
        line,
        format!(
            "Conflictus generis in {name}: genus '{}' valorem eiusdem generis requirit, sed genus '{}' inventum est",
            expected.name(),
            actual.name(),
        ),
    )
}

fn values_equal(
    left: &Value,
    right: &Value,
    operator: ComparisonOperator,
    line: usize,
) -> Result<bool, LanguageError> {
    match (left, right) {
        (Value::Numerus(left), Value::Numerus(right)) => Ok(left == right),
        (Value::Textus(left), Value::Textus(right)) => Ok(left == right),
        (Value::Veritas(left), Value::Veritas(right)) => Ok(left == right),
        (Value::Nihil, Value::Nihil) => Ok(true),
        (Value::Collection(_), Value::Collection(_)) => Err(LanguageError::new(
            line,
            "Comparatio collectionum nondum permittitur",
        )),
        _ => Err(LanguageError::new(
            line,
            format!(
                "Comparatio '{}' genera eadem requirit, sed genera '{}' et '{}' inventa sunt",
                comparison_symbol(operator),
                left.data_type().name(),
                right.data_type().name(),
            ),
        )),
    }
}

fn value_is_in_collection(
    sought: &Value,
    collection: &Value,
    line: usize,
) -> Result<bool, LanguageError> {
    if matches!(sought, Value::Collection(_)) {
        return Err(LanguageError::new(
            line,
            "Comparatio 'in' valorem primitivum ad sinistram requirit",
        ));
    }

    let Value::Collection(elements) = collection else {
        return Err(LanguageError::new(
            line,
            format!(
                "Comparatio 'in' collectionem ad dextram requirit, sed genus '{}' inventum est",
                collection.data_type().name()
            ),
        ));
    };

    Ok(elements
        .iter()
        .any(|element| primitive_values_equal(element, sought)))
}

fn primitive_values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Numerus(left), Value::Numerus(right)) => left == right,
        (Value::Textus(left), Value::Textus(right)) => left == right,
        (Value::Veritas(left), Value::Veritas(right)) => left == right,
        (Value::Nihil, Value::Nihil) => true,
        _ => false,
    }
}

fn comparison_symbol(operator: ComparisonOperator) -> &'static str {
    match operator {
        ComparisonOperator::GreaterThan => ">",
        ComparisonOperator::GreaterThanOrEqual => ">=",
        ComparisonOperator::LessThan => "<",
        ComparisonOperator::LessThanOrEqual => "<=",
        ComparisonOperator::NotEqual => "inaequalis",
        ComparisonOperator::Equal => "aequalis",
        ComparisonOperator::In => "in",
    }
}

fn append_value(output: &mut String, value: &Value, line: usize) -> Result<(), LanguageError> {
    match value {
        Value::Numerus(number) => output.push_str(&number.to_string()),
        Value::Textus(text) => output.push_str(text),
        Value::Veritas(true) => output.push_str("verum"),
        Value::Veritas(false) => output.push_str("falsum"),
        Value::Nihil => output.push_str("nihil"),
        Value::Collection(_) => {
            return Err(LanguageError::new(
                line,
                "scribe collectionem directe scribere non potest",
            ));
        }
    }
    Ok(())
}
