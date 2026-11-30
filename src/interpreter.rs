use std::collections::{HashMap, hash_map::Entry};

use crate::{LanguageError, ScribeArgument, Statement, Value};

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
        }
    }

    Ok(())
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
