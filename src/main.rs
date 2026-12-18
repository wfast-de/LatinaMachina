use std::{
    env, fs,
    io::{self, Read},
    path::Path,
};

fn main() {
    let source = read_source().unwrap_or_else(|error| {
        eprintln!("Error lectionis: {error}");
        std::process::exit(1);
    });

    match latinamachina::run(&source) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("Error:\n{}", error.render(&source));
            std::process::exit(1);
        }
    }
}

fn read_source() -> Result<String, String> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();

    match arguments.as_slice() {
        [] => {
            let mut source = String::new();
            io::stdin()
                .read_to_string(&mut source)
                .map_err(|error| error.to_string())?;
            Ok(source)
        }
        [path] => fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", Path::new(path).display())),
        _ => {
            eprintln!("Usus: latinamachina [via]");
            std::process::exit(2);
        }
    }
}
