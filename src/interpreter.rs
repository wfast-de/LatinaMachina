use std::collections::{HashMap, hash_map::Entry};

use crate::{ComparisonOperator, Expression, LanguageError, ScribeArgument, Statement, Value};

pub(crate) fn interpret(program: &[Statement]) -> Result<String, LanguageError> {
    let mut output = String::new();
    let mut data = HashMap::new();
    execute(program, &mut output, &mut data)?;
    Ok(output)
}

fn execute(
    statements: &[Statement],
    output: &mut String,
    data: &mut HashMap<String, Value>,
) -> Result<(), LanguageError> {
    for statement in statements {
        match statement {
            Statement::Scribe { argument, line } => {
                match argument {
                    ScribeArgument::Text(text) => output.push_str(text),
                    ScribeArgument::Reference(name) => {
                        let value = data.get(name).ok_or_else(|| {
                            LanguageError::new(
                                *line,
                                format!("Referentia dati {name} non declarata est"),
                            )
                        })?;
                        append_value(output, value);
                    }
                }
                output.push('\n');
            }
            Statement::Repeat { count, body } => {
                for _ in 0..*count {
                    execute(body, output, data)?;
                }
            }
            Statement::Declaration { name, value, line } => match data.entry(name.clone()) {
                Entry::Vacant(entry) => {
                    entry.insert(value.clone());
                }
                Entry::Occupied(_) => {
                    return Err(LanguageError::new(
                        *line,
                        format!("{name} iam declarata est; assignatio nova nondum definita est"),
                    ));
                }
            },
            Statement::Conditional {
                branches,
                otherwise,
            } => {
                let mut branch_executed = false;
                for branch in branches {
                    if evaluate_condition(&branch.condition, data, branch.line)? {
                        execute(&branch.body, output, data)?;
                        branch_executed = true;
                        break;
                    }
                }

                if !branch_executed && let Some(body) = otherwise {
                    execute(body, output, data)?;
                }
            }
        }
    }

    Ok(())
}

fn evaluate_condition(
    expression: &Expression,
    data: &HashMap<String, Value>,
    line: usize,
) -> Result<bool, LanguageError> {
    let value = evaluate_expression(expression, data, line)?;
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
    data: &HashMap<String, Value>,
    line: usize,
) -> Result<Value, LanguageError> {
    match expression {
        Expression::Literal(value) => Ok(value.clone()),
        Expression::Reference(name) => data.get(name).cloned().ok_or_else(|| {
            LanguageError::new(line, format!("Referentia dati {name} non declarata est"))
        }),
        Expression::Comparison {
            left,
            operator,
            right,
        } => {
            let left = evaluate_expression(left, data, line)?;
            let right = evaluate_expression(right, data, line)?;
            let result = match operator {
                ComparisonOperator::Equal => values_equal(&left, &right, *operator, line)?,
                ComparisonOperator::NotEqual => !values_equal(&left, &right, *operator, line)?,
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
                        ComparisonOperator::Equal | ComparisonOperator::NotEqual => unreachable!(),
                    }
                }
            };
            Ok(Value::Veritas(result))
        }
    }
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

fn comparison_symbol(operator: ComparisonOperator) -> &'static str {
    match operator {
        ComparisonOperator::GreaterThan => ">",
        ComparisonOperator::GreaterThanOrEqual => ">=",
        ComparisonOperator::LessThan => "<",
        ComparisonOperator::LessThanOrEqual => "<=",
        ComparisonOperator::NotEqual => "!=",
        ComparisonOperator::Equal => "aequalis",
    }
}

fn append_value(output: &mut String, value: &Value) {
    match value {
        Value::Numerus(number) => output.push_str(&number.to_string()),
        Value::Textus(text) => output.push_str(text),
        Value::Veritas(true) => output.push_str("verum"),
        Value::Veritas(false) => output.push_str("falsum"),
        Value::Nihil => output.push_str("nihil"),
    }
}
