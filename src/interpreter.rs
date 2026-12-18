use std::collections::{HashMap, HashSet, hash_map::Entry};
use std::io::{BufRead, Write};

use crate::{
    ArithmeticOperator, CollectExpression, ComparisonOperator, DataType, Expression,
    FunctionParameter, GrammaticalNumber, Initializer, LanguageError, LogicalOperator,
    LoopReference, LoopTarget, RepeatSource, Statement, Value,
};

pub(crate) fn interpret(
    program: &[Statement],
    input: &mut dyn BufRead,
    output: &mut dyn Write,
) -> Result<(), LanguageError> {
    let mut interpreter = Interpreter::new(input, output);
    let control = interpreter.execute(program)?;
    debug_assert!(matches!(control, LoopControl::None));
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
enum LoopControl {
    None,
    Continue(usize),
    Break(usize),
    Return(Value),
}

enum RepeatIteration {
    Completed(Option<Value>),
    Continue,
    Break,
    Propagate(LoopControl),
}

struct Environment {
    scopes: Vec<HashMap<String, Binding>>,
}

struct Binding {
    value: Value,
    declared_type: Option<DataType>,
    number: GrammaticalNumber,
}

struct LoopFrame {
    value: Option<Value>,
    index: Option<usize>,
}

#[derive(Clone)]
struct Function {
    parameters: Vec<FunctionParameter>,
    expected_return_type: Option<DataType>,
    implementation: FunctionImplementation,
    line: usize,
}

#[derive(Clone)]
enum FunctionImplementation {
    User(Vec<Statement>),
    Dic,
    Accipe,
    Numera,
}

struct Interpreter<'io> {
    input: &'io mut dyn BufRead,
    output: &'io mut dyn Write,
    data: Environment,
    functions: HashMap<String, Function>,
    loop_frames: Vec<LoopFrame>,
}

impl<'io> Interpreter<'io> {
    fn new(input: &'io mut dyn BufRead, output: &'io mut dyn Write) -> Self {
        let functions = HashMap::from([
            (
                "dic".to_owned(),
                Function {
                    parameters: vec![FunctionParameter {
                        name: "Valor".to_owned(),
                        expected_type: None,
                    }],
                    expected_return_type: Some(DataType::Nihil),
                    implementation: FunctionImplementation::Dic,
                    line: 1,
                },
            ),
            (
                "accipe".to_owned(),
                Function {
                    parameters: Vec::new(),
                    expected_return_type: Some(DataType::Textus),
                    implementation: FunctionImplementation::Accipe,
                    line: 1,
                },
            ),
            (
                "numera".to_owned(),
                Function {
                    parameters: vec![FunctionParameter {
                        name: "Elementa".to_owned(),
                        expected_type: Some(DataType::Collectio),
                    }],
                    expected_return_type: Some(DataType::Numerus),
                    implementation: FunctionImplementation::Numera,
                    line: 1,
                },
            ),
        ]);
        Self {
            input,
            output,
            data: Environment::new(),
            functions,
            loop_frames: Vec::new(),
        }
    }
}

impl Environment {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    fn get(&self, name: &str) -> Option<&Value> {
        self.get_binding(name).map(|binding| &binding.value)
    }

    fn get_binding(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn get_mut(&mut self, name: &str) -> Option<&mut Binding> {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
    }

    fn declare(
        &mut self,
        name: String,
        value: Value,
        declared_type: Option<DataType>,
        number: GrammaticalNumber,
    ) -> bool {
        match self
            .scopes
            .last_mut()
            .expect("ambitus semper adest")
            .entry(name)
        {
            Entry::Vacant(entry) => {
                entry.insert(Binding {
                    value,
                    declared_type,
                    number,
                });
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

impl Interpreter<'_> {
    fn execute(&mut self, statements: &[Statement]) -> Result<LoopControl, LanguageError> {
        for statement in statements {
            match statement {
                Statement::Repeat { source, body, line } => {
                    let (_, control) = execute_repeat(source, body, None, *line, self)?;
                    if control != LoopControl::None {
                        return Ok(control);
                    }
                }
                Statement::Add {
                    value,
                    collection,
                    line,
                } => {
                    let value = evaluate_expression(value, self, *line)?;
                    let target = self
                        .data
                        .get_mut(collection)
                        .ok_or_else(|| undeclared_reference(*line, collection))?;
                    if target.number != GrammaticalNumber::Plural {
                        return Err(LanguageError::new(
                            *line,
                            format!(
                                "adde collectionem pluralem requirit, sed {collection} cum 'sit' declarata et generis '{}' est",
                                target.value.data_type().name()
                            ),
                        ));
                    }
                    let actual_type = target.value.data_type();
                    match &mut target.value {
                        Value::Collection(elements) => elements.push(value),
                        Value::Nihil => target.value = Value::Collection(vec![value]),
                        _ => {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "adde collectionem requirit, sed {collection} generis '{}' est",
                                    actual_type.name()
                                ),
                            ));
                        }
                    }
                }
                Statement::Remove {
                    collection,
                    index,
                    line,
                } => {
                    if self.data.get_binding(collection).is_none() {
                        return Err(undeclared_reference(*line, collection));
                    }
                    let index = evaluate_expression(index, self, *line)?;
                    let target = self
                        .data
                        .get_mut(collection)
                        .expect("collectio ante evaluationem inventa est");
                    let actual_type = target.value.data_type();
                    let number = target.number;
                    match &mut target.value {
                        Value::Collection(elements) => {
                            let index = validated_collection_index(&index, elements.len(), *line)?;
                            elements.remove(index);
                        }
                        Value::Nihil if number == GrammaticalNumber::Plural => {
                            validated_collection_index(&index, 0, *line)?;
                            unreachable!("index collectionis vacuae validus esse non potest");
                        }
                        _ => {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "tolle collectionem requirit, sed {collection} generis '{}' est",
                                    actual_type.name()
                                ),
                            ));
                        }
                    }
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
                    number,
                    line,
                } => {
                    reject_function_data_name(name, &self.functions, *line)?;
                    if let (Some(expected_type), Initializer::Expression(expression)) =
                        (expected_type, initializer)
                    {
                        validate_expression_result_types(
                            expression,
                            *expected_type,
                            &self.data,
                            &self.functions,
                            &self.loop_frames,
                            *line,
                            name,
                        )?;
                    }
                    let (value, control) = evaluate_initializer(initializer, self, *line)?;
                    if let Some(expected_type) = expected_type
                        && *expected_type != value.data_type()
                        && value.data_type() != DataType::Nihil
                    {
                        return Err(type_conflict(
                            *line,
                            name,
                            *expected_type,
                            value.data_type(),
                        ));
                    }

                    if !self
                        .data
                        .declare(name.clone(), value, *expected_type, *number)
                    {
                        return Err(LanguageError::new(
                            *line,
                            format!("{name} iam declarata est; 'fit' ad mutationem adhibe"),
                        ));
                    }
                    if control != LoopControl::None {
                        return Ok(control);
                    }
                }
                Statement::Assignment {
                    name,
                    initializer,
                    number,
                    line,
                } => {
                    let binding = self
                        .data
                        .get_binding(name)
                        .ok_or_else(|| undeclared_reference(*line, name))?;
                    let current_type = binding.value.data_type();
                    let declared_type = binding.declared_type;
                    let declared_number = binding.number;
                    if let (Some(declared_type), Initializer::Expression(expression)) =
                        (declared_type, initializer)
                    {
                        validate_expression_result_types(
                            expression,
                            declared_type,
                            &self.data,
                            &self.functions,
                            &self.loop_frames,
                            *line,
                            name,
                        )?;
                    }

                    let (value, control) = evaluate_initializer(initializer, self, *line)?;
                    let actual_type = value.data_type();

                    match number {
                        GrammaticalNumber::Singular
                            if declared_number == GrammaticalNumber::Plural
                                || actual_type == DataType::Collectio =>
                        {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "'fit' datum singulare requirit, sed {name} collectio est; 'fiunt' adhibe"
                                ),
                            ));
                        }
                        GrammaticalNumber::Plural
                            if declared_number != GrammaticalNumber::Plural =>
                        {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "'fiunt' collectionem requirit, sed {name} generis '{}' est; 'fit' adhibe",
                                    current_type.name()
                                ),
                            ));
                        }
                        GrammaticalNumber::Singular | GrammaticalNumber::Plural => {}
                    }

                    if let Some(expected_type) = declared_type
                        && expected_type != actual_type
                        && actual_type != DataType::Nihil
                    {
                        return Err(type_conflict(*line, name, expected_type, actual_type));
                    }
                    self.data
                        .get_mut(name)
                        .expect("referentia ante mutationem inventa est")
                        .value = value;
                    if control != LoopControl::None {
                        return Ok(control);
                    }
                }
                Statement::CollectionElementAssignment {
                    collection,
                    index,
                    value,
                    line,
                } => {
                    if self.data.get_binding(collection).is_none() {
                        return Err(undeclared_reference(*line, collection));
                    }
                    let index = evaluate_expression(index, self, *line)?;
                    let value = evaluate_expression(value, self, *line)?;
                    let target = self
                        .data
                        .get_mut(collection)
                        .expect("collectio ante evaluationem inventa est");
                    let actual_type = target.value.data_type();
                    let number = target.number;
                    match &mut target.value {
                        Value::Collection(elements) => {
                            let index = validated_collection_index(&index, elements.len(), *line)?;
                            elements[index] = value;
                        }
                        Value::Nihil if number == GrammaticalNumber::Plural => {
                            validated_collection_index(&index, 0, *line)?;
                            unreachable!("index collectionis vacuae validus esse non potest");
                        }
                        _ => {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "Mutatio elementi collectionem requirit, sed {collection} generis '{}' est",
                                    actual_type.name()
                                ),
                            ));
                        }
                    }
                }
                Statement::Conditional {
                    branches,
                    otherwise,
                } => {
                    let mut branch_executed = false;
                    for branch in branches {
                        if evaluate_condition(&branch.condition, self, branch.line)? {
                            let control = self.execute(&branch.body)?;
                            if control != LoopControl::None {
                                return Ok(control);
                            }
                            branch_executed = true;
                            break;
                        }
                    }

                    if !branch_executed && let Some(body) = otherwise {
                        let control = self.execute(body)?;
                        if control != LoopControl::None {
                            return Ok(control);
                        }
                    }
                }
                Statement::FunctionDefinition {
                    name,
                    parameters,
                    expected_return_type,
                    body,
                    line,
                } => {
                    if self.functions.contains_key(name) {
                        return Err(LanguageError::new(
                            *line,
                            format!("Functio {name} iam definita est"),
                        ));
                    }
                    let reference_name = function_reference_name(name);
                    if self.data.get(&reference_name).is_some() {
                        return Err(LanguageError::new(
                            *line,
                            format!(
                                "Functio {name} definiri non potest, quia datum {reference_name} iam declaratum est"
                            ),
                        ));
                    }
                    let parameters = parameters.clone().unwrap_or_else(|| {
                        infer_parameters(body, &self.data, &self.functions, name)
                    });
                    for parameter in &parameters {
                        if paired_function_exists(&parameter.name, &self.functions, Some(name)) {
                            return Err(LanguageError::new(
                                *line,
                                format!(
                                    "Parameter {} cum nomine functionis confligit",
                                    parameter.name
                                ),
                            ));
                        }
                    }
                    self.functions.insert(
                        name.clone(),
                        Function {
                            parameters,
                            expected_return_type: *expected_return_type,
                            implementation: FunctionImplementation::User(body.clone()),
                            line: *line,
                        },
                    );
                }
                Statement::Return { expression, line } => {
                    return Ok(LoopControl::Return(evaluate_expression(
                        expression, self, *line,
                    )?));
                }
                Statement::Expression { expression, line } => {
                    evaluate_expression(expression, self, *line)?;
                }
            }
        }

        Ok(LoopControl::None)
    }
}

fn execute_repeat(
    source: &RepeatSource,
    body: &[Statement],
    result_expression: Option<&Expression>,
    line: usize,
    interpreter: &mut Interpreter,
) -> Result<(Option<Value>, LoopControl), LanguageError> {
    let mut collected = Vec::new();
    let mut propagated = LoopControl::None;

    match source {
        RepeatSource::Count(count) => {
            for _ in 0..*count {
                let iteration = execute_repeat_iteration(
                    body,
                    result_expression,
                    line,
                    LoopFrame {
                        value: None,
                        index: None,
                    },
                    interpreter,
                )?;
                if !apply_repeat_iteration(iteration, &mut collected, &mut propagated) {
                    break;
                }
            }
        }
        RepeatSource::Range { start, end } => {
            let start = evaluate_expression(start, interpreter, line)?;
            let end = evaluate_expression(end, interpreter, line)?;
            let Value::Numerus(start) = start else {
                return Err(range_type_error(line, "initialis", start.data_type()));
            };
            let Value::Numerus(end) = end else {
                return Err(range_type_error(line, "finalis", end.data_type()));
            };

            let mut current = start;
            while current <= end {
                let iteration = execute_repeat_iteration(
                    body,
                    result_expression,
                    line,
                    LoopFrame {
                        value: Some(Value::Numerus(current)),
                        index: None,
                    },
                    interpreter,
                )?;
                if !apply_repeat_iteration(iteration, &mut collected, &mut propagated) {
                    break;
                }

                let next = current + 1.0;
                if next <= current {
                    break;
                }
                current = next;
            }
        }
        RepeatSource::Collection(collection) => {
            let collection = evaluate_expression(collection, interpreter, line)?;
            let elements = match collection {
                Value::Collection(elements) => elements,
                Value::Nihil => Vec::new(),
                other => {
                    return Err(LanguageError::new(
                        line,
                        format!(
                            "repete per valorem iterabilem requirit, sed genus '{}' inventum est",
                            other.data_type().name()
                        ),
                    ));
                }
            };

            for (index, element) in elements.into_iter().enumerate() {
                let iteration = execute_repeat_iteration(
                    body,
                    result_expression,
                    line,
                    LoopFrame {
                        value: Some(element),
                        index: Some(index),
                    },
                    interpreter,
                )?;
                if !apply_repeat_iteration(iteration, &mut collected, &mut propagated) {
                    break;
                }
            }
        }
    }

    let result = result_expression.map(|_| {
        if collected.is_empty() {
            Value::Nihil
        } else {
            Value::Collection(collected)
        }
    });
    Ok((result, propagated))
}

fn evaluate_initializer(
    initializer: &Initializer,
    interpreter: &mut Interpreter,
    line: usize,
) -> Result<(Value, LoopControl), LanguageError> {
    match initializer {
        Initializer::Expression(expression) => Ok((
            evaluate_expression(expression, interpreter, line)?,
            LoopControl::None,
        )),
        Initializer::Collect(CollectExpression {
            source,
            body,
            value,
            line,
        }) => {
            let (result, control) = execute_repeat(source, body, Some(value), *line, interpreter)?;
            Ok((
                result.expect("ansae colligentes semper valorem reddunt"),
                control,
            ))
        }
    }
}

fn execute_repeat_iteration(
    body: &[Statement],
    result_expression: Option<&Expression>,
    line: usize,
    frame: LoopFrame,
    interpreter: &mut Interpreter,
) -> Result<RepeatIteration, LanguageError> {
    interpreter.data.push_scope();
    interpreter.loop_frames.push(frame);

    let result = interpreter.execute(body).and_then(|control| match control {
        LoopControl::None => match result_expression {
            Some(expression) => evaluate_expression(expression, interpreter, line)
                .map(|value| RepeatIteration::Completed(Some(value))),
            None => Ok(RepeatIteration::Completed(None)),
        },
        LoopControl::Continue(1) => Ok(RepeatIteration::Continue),
        LoopControl::Break(1) => Ok(RepeatIteration::Break),
        LoopControl::Continue(distance) => Ok(RepeatIteration::Propagate(LoopControl::Continue(
            distance - 1,
        ))),
        LoopControl::Break(distance) => {
            Ok(RepeatIteration::Propagate(LoopControl::Break(distance - 1)))
        }
        LoopControl::Return(value) => Ok(RepeatIteration::Propagate(LoopControl::Return(value))),
    });

    interpreter.loop_frames.pop();
    interpreter.data.pop_scope();
    result
}

fn apply_repeat_iteration(
    iteration: RepeatIteration,
    collected: &mut Vec<Value>,
    propagated: &mut LoopControl,
) -> bool {
    match iteration {
        RepeatIteration::Completed(value) => {
            collected.extend(value);
            true
        }
        RepeatIteration::Continue => true,
        RepeatIteration::Break => false,
        RepeatIteration::Propagate(control) => {
            *propagated = control;
            false
        }
    }
}

fn evaluate_condition(
    expression: &Expression,
    interpreter: &mut Interpreter,
    line: usize,
) -> Result<bool, LanguageError> {
    let value = evaluate_expression(expression, interpreter, line)?;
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
    interpreter: &mut Interpreter,
    line: usize,
) -> Result<Value, LanguageError> {
    match expression {
        Expression::Literal(value) => Ok(value.clone()),
        Expression::Reference(name) => {
            if let Some(value) = interpreter.data.get(name) {
                return Ok(value.clone());
            }
            if let Some(function) = paired_function_name(name)
                && interpreter.functions.contains_key(&function)
            {
                return Ok(Value::Function(function));
            }
            Err(undeclared_reference(line, name))
        }
        Expression::Pars(reference) => loop_value(&interpreter.loop_frames, *reference, line),
        Expression::Index(reference) => {
            collection_index(&interpreter.loop_frames, *reference, line)
        }
        Expression::Collection(elements) => {
            let mut values = Vec::with_capacity(elements.len());
            for element in elements {
                values.push(evaluate_expression(element, interpreter, line)?);
            }
            Ok(Value::Collection(values))
        }
        Expression::Comparison {
            left,
            operator,
            right,
        } => {
            let left = evaluate_expression(left, interpreter, line)?;
            let right = evaluate_expression(right, interpreter, line)?;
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
            let left = evaluate_expression(left, interpreter, line)?;
            let Value::Veritas(left) = left else {
                return Err(logical_type_error(line, *operator, left.data_type()));
            };

            if (*operator == LogicalOperator::And && !left)
                || (*operator == LogicalOperator::Or && left)
            {
                return Ok(Value::Veritas(left));
            }

            let right = evaluate_expression(right, interpreter, line)?;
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
            let value = evaluate_expression(expression, interpreter, line)?;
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
            let left = evaluate_expression(left, interpreter, line)?;
            let right = evaluate_expression(right, interpreter, line)?;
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
            let value = evaluate_expression(expression, interpreter, line)?;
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
        Expression::Conditional {
            branches,
            otherwise,
        } => {
            for branch in branches {
                if evaluate_condition(&branch.condition, interpreter, branch.line)? {
                    return evaluate_expression(&branch.value, interpreter, branch.line);
                }
            }

            match otherwise {
                Some(value) => evaluate_expression(value, interpreter, line),
                None => Ok(Value::Nihil),
            }
        }
        Expression::FunctionReference(function) => {
            if interpreter.functions.contains_key(function) {
                Ok(Value::Function(function.clone()))
            } else {
                Err(LanguageError::new(
                    line,
                    format!("Functio {function} non definita est"),
                ))
            }
        }
        Expression::Invocation {
            callee,
            arguments,
            line,
        } => {
            let callee = evaluate_expression(callee, interpreter, *line)?;
            let arguments = evaluate_invocation_arguments(arguments, *line, interpreter)?;
            call_invocable_value(callee, arguments, *line, interpreter)
        }
    }
}

fn evaluate_invocation_arguments(
    arguments: &[crate::InvocationArgument],
    line: usize,
    interpreter: &mut Interpreter,
) -> Result<Vec<Value>, LanguageError> {
    let mut values = Vec::with_capacity(arguments.len());
    for argument in arguments {
        values.push((
            evaluate_expression(&argument.expression, interpreter, line)?,
            argument.invoke,
        ));
    }

    while let Some(position) = values.iter().rposition(|(_, invoke)| *invoke) {
        let arity = invocation_arity(&values[position].0, line, interpreter)?;
        let available = values.len().saturating_sub(position + 1);
        if available < arity {
            let expected = match &values[position].0 {
                Value::Function(name) => format!("Functio {name} {arity} parametros"),
                Value::Collection(_) => "Collectio unum indicem".into(),
                _ => unreachable!("invocation_arity valorem invocabilem probavit"),
            };
            return Err(LanguageError::new(
                line,
                format!("{expected} exspectat, sed {available} accepit"),
            ));
        }
        let nested_arguments: Vec<Value> = values
            .drain(position + 1..position + 1 + arity)
            .map(|(value, _)| value)
            .collect();
        let callee = values[position].0.clone();
        let result = call_invocable_value(callee, nested_arguments, line, interpreter)?;
        values[position] = (result, false);
    }

    Ok(values.into_iter().map(|(value, _)| value).collect())
}

fn invocation_arity(
    callee: &Value,
    line: usize,
    interpreter: &Interpreter<'_>,
) -> Result<usize, LanguageError> {
    match callee {
        Value::Function(name) => interpreter
            .functions
            .get(name)
            .map(|function| function.parameters.len())
            .ok_or_else(|| LanguageError::new(line, format!("Functio {name} non definita est"))),
        Value::Collection(_) => Ok(1),
        _ => Err(LanguageError::new(
            line,
            format!(
                "'cum' functionem vel collectionem requirit, sed genus '{}' inventum est",
                callee.data_type().name()
            ),
        )),
    }
}

fn call_invocable_value(
    callee: Value,
    arguments: Vec<Value>,
    line: usize,
    interpreter: &mut Interpreter,
) -> Result<Value, LanguageError> {
    match callee {
        Value::Function(name) => call_named_function(&name, arguments, line, interpreter),
        Value::Collection(elements) => access_collection(&elements, &arguments, line),
        other => Err(LanguageError::new(
            line,
            format!(
                "Invocatio functionem vel collectionem requirit, sed genus '{}' inventum est",
                other.data_type().name()
            ),
        )),
    }
}

fn access_collection(
    elements: &[Value],
    arguments: &[Value],
    line: usize,
) -> Result<Value, LanguageError> {
    if arguments.len() != 1 {
        return Err(LanguageError::new(
            line,
            format!(
                "Collectio unum indicem exspectat, sed {} accepit",
                arguments.len()
            ),
        ));
    }

    let index = validated_collection_index(&arguments[0], elements.len(), line)?;
    Ok(elements[index].clone())
}

fn validated_collection_index(
    value: &Value,
    collection_length: usize,
    line: usize,
) -> Result<usize, LanguageError> {
    let Value::Numerus(index) = value else {
        return Err(LanguageError::new(
            line,
            format!(
                "Index collectionis numerus esse debet, sed genus '{}' inventum est",
                value.data_type().name()
            ),
        ));
    };
    if *index < 0.0 || index.fract() != 0.0 || *index > usize::MAX as f64 {
        return Err(LanguageError::new(
            line,
            format!(
                "Index collectionis integer non negativus esse debet, sed {index} inventus est"
            ),
        ));
    }

    let index = *index as usize;
    if index >= collection_length {
        return Err(LanguageError::new(
            line,
            format!(
                "Index {index} extra collectionem cum {} elementis est",
                collection_length
            ),
        ));
    }
    Ok(index)
}

fn call_named_function(
    name: &str,
    values: Vec<Value>,
    line: usize,
    interpreter: &mut Interpreter,
) -> Result<Value, LanguageError> {
    let function = interpreter
        .functions
        .get(name)
        .cloned()
        .ok_or_else(|| LanguageError::new(line, format!("Functio {name} non definita est")))?;

    if values.len() != function.parameters.len() {
        if matches!(function.implementation, FunctionImplementation::Dic) {
            return Err(LanguageError::new(
                line,
                format!(
                    "dic unum argumentum exspectat, sed {} accepit",
                    values.len()
                ),
            ));
        }
        return Err(LanguageError::new(
            line,
            format!(
                "Functio {name} {} parametros exspectat, sed {} accepit",
                function.parameters.len(),
                values.len()
            ),
        ));
    }

    for (parameter, value) in function.parameters.iter().zip(&values) {
        if let Some(expected_type) = parameter.expected_type
            && value.data_type() != expected_type
            && value.data_type() != DataType::Nihil
        {
            return Err(LanguageError::new(
                line,
                format!(
                    "Parameter {} functionis {name} genus '{}' requirit, sed genus '{}' accepit",
                    parameter.name,
                    expected_type.name(),
                    value.data_type().name()
                ),
            ));
        }
    }

    let value = match &function.implementation {
        FunctionImplementation::User(body) => {
            interpreter.data.push_scope();
            for (parameter, value) in function.parameters.iter().zip(values) {
                let declared = interpreter.data.declare(
                    parameter.name.clone(),
                    value,
                    parameter.expected_type,
                    GrammaticalNumber::Singular,
                );
                debug_assert!(declared);
            }

            let result = execute_function_body(body, interpreter);
            interpreter.data.pop_scope();
            result?
        }
        FunctionImplementation::Dic => {
            let value = values
                .into_iter()
                .next()
                .expect("functio dic unum valorem probatum accepit");
            let mut rendered = String::new();
            append_value(&mut rendered, &value, line)?;
            writeln!(&mut *interpreter.output, "{rendered}").map_err(|error| {
                LanguageError::new(line, format!("Effectus emitti non potuit: {error}"))
            })?;
            Value::Nihil
        }
        FunctionImplementation::Accipe => {
            interpreter.output.flush().map_err(|error| {
                LanguageError::new(line, format!("Effectus emitti non potuit: {error}"))
            })?;
            let mut received = String::new();
            let length = interpreter
                .input
                .read_line(&mut received)
                .map_err(|error| {
                    LanguageError::new(line, format!("Ingressus accipi non potuit: {error}"))
                })?;
            if length == 0 {
                Value::Nihil
            } else {
                if received.ends_with('\n') {
                    received.pop();
                    if received.ends_with('\r') {
                        received.pop();
                    }
                }
                Value::Textus(received)
            }
        }
        FunctionImplementation::Numera => {
            let value = values
                .into_iter()
                .next()
                .expect("functio numera unum valorem probatum accepit");
            match value {
                Value::Collection(elements) => Value::Numerus(elements.len() as f64),
                Value::Nihil => Value::Numerus(0.0),
                _ => unreachable!("parameter functionis numera collectionem probavit"),
            }
        }
    };

    if let Some(expected_type) = function.expected_return_type
        && value.data_type() != expected_type
        && value.data_type() != DataType::Nihil
    {
        return Err(LanguageError::new(
            function.line,
            format!(
                "Functio {name} genus '{}' reddere debet, sed genus '{}' reddidit",
                expected_type.name(),
                value.data_type().name()
            ),
        ));
    }

    Ok(value)
}

fn execute_function_body(
    body: &[Statement],
    interpreter: &mut Interpreter,
) -> Result<Value, LanguageError> {
    for (index, statement) in body.iter().enumerate() {
        if index + 1 == body.len()
            && let Statement::Expression { expression, line } = statement
        {
            return evaluate_expression(expression, interpreter, *line);
        }

        match interpreter.execute(std::slice::from_ref(statement))? {
            LoopControl::None => {}
            LoopControl::Return(value) => return Ok(value),
            LoopControl::Continue(_) | LoopControl::Break(_) => {
                return Err(LanguageError::new(
                    1,
                    "Imperium ansae corpus functionis inopinate reliquit",
                ));
            }
        }
    }

    Ok(Value::Nihil)
}

fn validate_expression_result_types(
    expression: &Expression,
    expected: DataType,
    data: &Environment,
    functions: &HashMap<String, Function>,
    loop_frames: &[LoopFrame],
    line: usize,
    name: &str,
) -> Result<(), LanguageError> {
    for actual in expression_result_types(expression, data, functions, loop_frames, line)? {
        if actual != expected && actual != DataType::Nihil {
            return Err(type_conflict(line, name, expected, actual));
        }
    }
    Ok(())
}

fn expression_result_types(
    expression: &Expression,
    data: &Environment,
    functions: &HashMap<String, Function>,
    loop_frames: &[LoopFrame],
    line: usize,
) -> Result<Vec<DataType>, LanguageError> {
    let types = match expression {
        Expression::Literal(value) => vec![value.data_type()],
        Expression::Reference(name) => {
            if let Some(binding) = data.get_binding(name) {
                vec![
                    binding
                        .declared_type
                        .unwrap_or_else(|| binding.value.data_type()),
                ]
            } else if paired_function_name(name)
                .is_some_and(|function| functions.contains_key(&function))
            {
                vec![DataType::Functio]
            } else {
                return Err(undeclared_reference(line, name));
            }
        }
        Expression::Pars(reference) => {
            vec![loop_value(loop_frames, *reference, line)?.data_type()]
        }
        Expression::Index(reference) => {
            collection_index(loop_frames, *reference, line)?;
            vec![DataType::Numerus]
        }
        Expression::Collection(_) => vec![DataType::Collectio],
        Expression::Comparison { .. } | Expression::Logical { .. } | Expression::Not(_) => {
            vec![DataType::Veritas]
        }
        Expression::Arithmetic { .. } | Expression::Negate(_) => vec![DataType::Numerus],
        Expression::Conditional {
            branches,
            otherwise,
        } => {
            let mut types = Vec::new();
            for branch in branches {
                for data_type in expression_result_types(
                    &branch.value,
                    data,
                    functions,
                    loop_frames,
                    branch.line,
                )? {
                    if !types.contains(&data_type) {
                        types.push(data_type);
                    }
                }
            }
            if let Some(otherwise) = otherwise {
                for data_type in
                    expression_result_types(otherwise, data, functions, loop_frames, line)?
                {
                    if !types.contains(&data_type) {
                        types.push(data_type);
                    }
                }
            } else if !types.contains(&DataType::Nihil) {
                types.push(DataType::Nihil);
            }
            types
        }
        Expression::FunctionReference(_) => vec![DataType::Functio],
        Expression::Invocation { .. } => Vec::new(),
    };
    Ok(types)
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
    loop_frames: &[LoopFrame],
    reference: LoopReference,
    line: usize,
) -> Result<Value, LanguageError> {
    let distance = match reference {
        LoopReference::Current => 0,
        LoopReference::Prior => 1,
    };
    loop_frames
        .iter()
        .rev()
        .filter_map(|frame| frame.value.as_ref())
        .nth(distance)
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
    loop_frames: &[LoopFrame],
    reference: LoopReference,
    line: usize,
) -> Result<Value, LanguageError> {
    let distance = match reference {
        LoopReference::Current => 0,
        LoopReference::Prior => 1,
    };
    loop_frames
        .iter()
        .rev()
        .filter_map(|frame| frame.index)
        .nth(distance)
        .map(|index| Value::Numerus(index as f64))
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

fn paired_function_name(reference: &str) -> Option<String> {
    let mut characters = reference.chars();
    let first = characters.next()?;
    if !first.is_uppercase() {
        return None;
    }
    Some(first.to_lowercase().chain(characters).collect())
}

fn function_reference_name(function: &str) -> String {
    let mut characters = function.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    first.to_uppercase().chain(characters).collect()
}

fn paired_function_exists(
    data_name: &str,
    functions: &HashMap<String, Function>,
    additional_function: Option<&str>,
) -> bool {
    paired_function_name(data_name).is_some_and(|function| {
        functions.contains_key(&function) || additional_function == Some(function.as_str())
    })
}

fn reject_function_data_name(
    data_name: &str,
    functions: &HashMap<String, Function>,
    line: usize,
) -> Result<(), LanguageError> {
    if let Some(function) = paired_function_name(data_name)
        && functions.contains_key(&function)
    {
        return Err(LanguageError::new(
            line,
            format!(
                "Datum {data_name} declarari non potest, quia est referentia functionis {function}"
            ),
        ));
    }
    Ok(())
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
        (Value::Function(left), Value::Function(right)) => Ok(left == right),
        (Value::Collection(left), Value::Collection(right)) => {
            Ok(collection_values_equal(left, right))
        }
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

fn collection_values_equal(left: &[Value], right: &[Value]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| structural_values_equal(left, right))
}

fn structural_values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Numerus(left), Value::Numerus(right)) => left == right,
        (Value::Textus(left), Value::Textus(right)) => left == right,
        (Value::Veritas(left), Value::Veritas(right)) => left == right,
        (Value::Nihil, Value::Nihil) => true,
        (Value::Function(left), Value::Function(right)) => left == right,
        (Value::Collection(left), Value::Collection(right)) => collection_values_equal(left, right),
        _ => false,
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
        (Value::Function(left), Value::Function(right)) => left == right,
        _ => false,
    }
}

fn infer_parameters(
    body: &[Statement],
    outer: &Environment,
    functions: &HashMap<String, Function>,
    current_function: &str,
) -> Vec<FunctionParameter> {
    let mut local_names = HashSet::new();
    collect_local_names(body, &mut local_names);

    let mut references = Vec::new();
    collect_statement_references(body, &mut references);

    let mut seen = HashSet::new();
    references
        .into_iter()
        .filter(|name| {
            !local_names.contains(name)
                && outer.get(name).is_none()
                && !paired_function_exists(name, functions, Some(current_function))
                && seen.insert(name.clone())
        })
        .map(|name| FunctionParameter {
            name,
            expected_type: None,
        })
        .collect()
}

fn collect_local_names(statements: &[Statement], names: &mut HashSet<String>) {
    for statement in statements {
        match statement {
            Statement::Declaration {
                name, initializer, ..
            } => {
                names.insert(name.clone());
                if let Initializer::Collect(collect) = initializer {
                    collect_local_names(&collect.body, names);
                }
            }
            Statement::Repeat { body, .. } => collect_local_names(body, names),
            Statement::Conditional {
                branches,
                otherwise,
            } => {
                for branch in branches {
                    collect_local_names(&branch.body, names);
                }
                if let Some(otherwise) = otherwise {
                    collect_local_names(otherwise, names);
                }
            }
            Statement::FunctionDefinition { .. }
            | Statement::Add { .. }
            | Statement::Remove { .. }
            | Statement::Praeteri(_)
            | Statement::Exi(_)
            | Statement::Assignment { .. }
            | Statement::CollectionElementAssignment { .. }
            | Statement::Return { .. }
            | Statement::Expression { .. } => {}
        }
    }
}

fn collect_statement_references(statements: &[Statement], references: &mut Vec<String>) {
    for statement in statements {
        match statement {
            Statement::Return { expression, .. } | Statement::Expression { expression, .. } => {
                collect_expression_references(expression, references);
            }
            Statement::Repeat { source, body, .. } => {
                collect_repeat_references(source, references);
                collect_statement_references(body, references);
            }
            Statement::Add {
                value, collection, ..
            } => {
                collect_expression_references(value, references);
                references.push(collection.clone());
            }
            Statement::Remove {
                collection, index, ..
            } => {
                references.push(collection.clone());
                collect_expression_references(index, references);
            }
            Statement::Declaration { initializer, .. } => {
                collect_initializer_references(initializer, references);
            }
            Statement::Assignment {
                name, initializer, ..
            } => {
                references.push(name.clone());
                collect_initializer_references(initializer, references);
            }
            Statement::CollectionElementAssignment {
                collection,
                index,
                value,
                ..
            } => {
                references.push(collection.clone());
                collect_expression_references(index, references);
                collect_expression_references(value, references);
            }
            Statement::Conditional {
                branches,
                otherwise,
            } => {
                for branch in branches {
                    collect_expression_references(&branch.condition, references);
                    collect_statement_references(&branch.body, references);
                }
                if let Some(otherwise) = otherwise {
                    collect_statement_references(otherwise, references);
                }
            }
            Statement::FunctionDefinition { .. } | Statement::Praeteri(_) | Statement::Exi(_) => {}
        }
    }
}

fn collect_initializer_references(initializer: &Initializer, references: &mut Vec<String>) {
    match initializer {
        Initializer::Expression(expression) => {
            collect_expression_references(expression, references);
        }
        Initializer::Collect(collect) => {
            collect_repeat_references(&collect.source, references);
            collect_statement_references(&collect.body, references);
            collect_expression_references(&collect.value, references);
        }
    }
}

fn collect_repeat_references(source: &RepeatSource, references: &mut Vec<String>) {
    match source {
        RepeatSource::Count(_) => {}
        RepeatSource::Range { start, end } => {
            collect_expression_references(start, references);
            collect_expression_references(end, references);
        }
        RepeatSource::Collection(expression) => {
            collect_expression_references(expression, references);
        }
    }
}

fn collect_expression_references(expression: &Expression, references: &mut Vec<String>) {
    match expression {
        Expression::Reference(name) => references.push(name.clone()),
        Expression::Collection(elements) => {
            for element in elements {
                collect_expression_references(element, references);
            }
        }
        Expression::Comparison { left, right, .. }
        | Expression::Logical { left, right, .. }
        | Expression::Arithmetic { left, right, .. } => {
            collect_expression_references(left, references);
            collect_expression_references(right, references);
        }
        Expression::Not(expression) | Expression::Negate(expression) => {
            collect_expression_references(expression, references);
        }
        Expression::Conditional {
            branches,
            otherwise,
        } => {
            for branch in branches {
                collect_expression_references(&branch.condition, references);
                collect_expression_references(&branch.value, references);
            }
            if let Some(otherwise) = otherwise {
                collect_expression_references(otherwise, references);
            }
        }
        Expression::Invocation {
            callee, arguments, ..
        } => {
            collect_expression_references(callee, references);
            for argument in arguments {
                collect_expression_references(&argument.expression, references);
            }
        }
        Expression::Literal(_)
        | Expression::FunctionReference(_)
        | Expression::Pars(_)
        | Expression::Index(_) => {}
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
        Value::Collection(elements) => append_collection(output, elements),
        Value::Function(_) => {
            return Err(LanguageError::new(
                line,
                "'dic' functionem directe ostendere non potest",
            ));
        }
    }
    Ok(())
}

fn append_collection(output: &mut String, elements: &[Value]) {
    output.push('(');
    for (index, element) in elements.iter().enumerate() {
        if index > 0 {
            output.push_str(", ");
        }
        append_collection_element(output, element);
    }
    output.push(')');
}

fn append_collection_element(output: &mut String, value: &Value) {
    match value {
        Value::Numerus(number) => output.push_str(&number.to_string()),
        Value::Textus(text) => {
            output.push('"');
            output.push_str(text);
            output.push('"');
        }
        Value::Veritas(true) => output.push_str("verum"),
        Value::Veritas(false) => output.push_str("falsum"),
        Value::Nihil => output.push_str("nihil"),
        Value::Collection(elements) => append_collection(output, elements),
        Value::Function(name) => output.push_str(&function_reference_name(name)),
    }
}
