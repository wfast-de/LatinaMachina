use crate::Statement;

pub(crate) fn interpret(program: &[Statement]) -> String {
    let mut output = String::new();
    execute(program, &mut output);
    output
}

fn execute(statements: &[Statement], output: &mut String) {
    for statement in statements {
        match statement {
            Statement::Scribe(text) => {
                output.push_str(text);
                output.push('\n');
            }
            Statement::Repeat { count, body } => {
                for _ in 0..*count {
                    execute(body, output);
                }
            }
        }
    }
}
