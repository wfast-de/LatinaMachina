use std::{
    env, fs,
    io::{self, Read},
    path::Path,
};

fn main() {
    let (source, source_uses_stdin) = read_source().unwrap_or_else(|error| {
        eprintln!("Error lectionis: {error}");
        std::process::exit(1);
    });

    let stdout = io::stdout();
    let mut output = stdout.lock();
    let result = if source_uses_stdin {
        let mut input = io::BufReader::new(io::empty());
        latinamachina::run_with_io(&source, &mut input, &mut output)
    } else {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        latinamachina::run_with_io(&source, &mut input, &mut output)
    };

    match result {
        Ok(()) => {}
        Err(error) => {
            eprintln!("Error:\n{}", error.render(&source));
            std::process::exit(1);
        }
    }
}

fn read_source() -> Result<(String, bool), String> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();

    match arguments.as_slice() {
        [] => {
            let mut source = String::new();
            io::stdin()
                .read_to_string(&mut source)
                .map_err(|error| error.to_string())?;
            Ok((source, true))
        }
        [path] => fs::read_to_string(path)
            .map(|source| (source, false))
            .map_err(|error| format!("{}: {error}", Path::new(path).display())),
        _ => {
            eprintln!("Usus: latinamachina [via]");
            std::process::exit(2);
        }
    }
}
