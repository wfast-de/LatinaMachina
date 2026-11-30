use std::collections::{HashMap, hash_map::Entry};

use crate::{LanguageError, Statement, Value};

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
            Statement::Scribe(text) => {
                output.push_str(text);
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
                        format!(
                            "{name} wurde bereits deklariert; Neuzuweisungen sind noch nicht definiert"
                        ),
                    ));
                }
            },
        }
    }

    Ok(())
}
