use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn run_cli(source: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_latinamachina"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("interpreter binary should start");

    child
        .stdin
        .take()
        .expect("stdin should be piped")
        .write_all(source.as_bytes())
        .expect("source should be written");

    child.wait_with_output().expect("interpreter should finish")
}

fn run_cli_file(path: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latinamachina"))
        .arg(path)
        .output()
        .expect("interpreter binary should run")
}

fn run_cli_file_with_input(path: &Path, input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_latinamachina"))
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("interpreter binary should run");

    child
        .stdin
        .take()
        .expect("stdin should be piped")
        .write_all(input.as_bytes())
        .expect("program input should be written");

    child.wait_with_output().expect("interpreter should finish")
}

#[test]
fn cli_executes_source_from_standard_input() {
    let output = run_cli("Nomen sit \"Marcus\"\ndic Nomen");

    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Marcus\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn cli_marks_the_source_location_of_an_error() {
    let output = run_cli("dic \"Salve\"\ndic \"Non terminatus");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success());
    assert!(stderr.contains("Linea 2, columna 5"));
    assert!(stderr.contains("2 | dic \"Non terminatus"));
    assert!(stderr.contains("|     ^^^^^^^^^^^^^^^"));
}

#[test]
fn cli_executes_a_source_file() {
    let path =
        std::env::temp_dir().join(format!("latinamachina-cli-{}.latina", std::process::id()));
    fs::write(&path, "dic \"Ex archivo\"").expect("temporary source file should be written");

    let output = run_cli_file(&path);
    fs::remove_file(&path).expect("temporary source file should be removed");

    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Ex archivo\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn cli_supplies_standard_input_to_a_source_file() {
    let path =
        std::env::temp_dir().join(format!("latinamachina-input-{}.latina", std::process::id()));
    fs::write(&path, "dic \"Nomen?\"\nNomen textus sit accipe\ndic Nomen")
        .expect("temporary source file should be written");

    let output = run_cli_file_with_input(&path, "Marcus\n");
    fs::remove_file(&path).expect("temporary source file should be removed");

    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Nomen?\nMarcus\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn cli_reports_a_missing_source_file() {
    let path = std::env::temp_dir().join(format!(
        "latinamachina-missing-{}.latina",
        std::process::id()
    ));
    let output = run_cli_file(&path);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success());
    assert!(stderr.contains("Error lectionis"));
    assert!(stderr.contains(&path.display().to_string()));
}
