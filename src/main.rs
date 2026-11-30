use std::io::{self, Read};

fn main() {
    let mut source = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut source) {
        eprintln!("Eingabefehler: {error}");
        std::process::exit(1);
    }

    match latinamachina::run(&source) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("Fehler: {error}");
            std::process::exit(1);
        }
    }
}
