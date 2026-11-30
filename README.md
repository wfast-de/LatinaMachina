# LatinaMachina

LatinaMachina is an experimental interpreted programming language whose syntax
and language concepts are intended to draw inspiration from Latin grammar.

The interpreter is written in Rust. LatinaMachina source files are parsed and
executed directly; they are not currently compiled into native executables.

## Status

The initial language foundation is implemented:

- `scribe` prints a string.
- `repete` repeats a block a specified number of times.
- `finis` closes the most recently opened block.
- Repetition blocks may be nested.
- `est` declares data and infers its type from the literal value.
- `numerus`, `textus`, `veritas`, and `nihil` are the available data types.

Keywords are lowercase and data identifiers begin with an uppercase letter.
Names are case-sensitive. Indentation has no syntactic meaning.

Function declarations, explicit type annotations, reassignment, expressions,
and conditions are not defined yet.

## Example

```text
Aetas est 40
Nomen est "Marcus"
Activus est verum

repete 3
    scribe "Salve"
finis

scribe "Finis"
```

## Data declarations

Data is declared with `est`; no explicit type annotation is required:

```text
Aetas est 40
Temperatura est 36.5
Nomen est "Marcus"
Activus est verum
Absens est falsum
Vacuum est nihil
```

All numbers, including literals such as `5` and `40`, have the type `numerus`
and are stored as floating-point values. Strings have the type `textus`,
`verum` and `falsum` have the type `veritas`, and `nihil` represents no value.
The types `integer` and `littera` do not exist.

Declarations currently accept literal values only. The syntax for functions,
explicit type annotations, and reassignment is intentionally left undefined.

## Build and test

[Rust and Cargo](https://www.rust-lang.org/tools/install) are required.

```console
cargo build
cargo test
```

## Run a program

The interpreter reads a LatinaMachina program from standard input. On Linux,
macOS, or Git Bash:

```console
cargo run --quiet < examples/programm.latina
```

On PowerShell:

```powershell
Get-Content -Raw examples/programm.latina | cargo run --quiet
```

## Author

Copyright 2026 Wilhelm Fast ([info@wfast.de](mailto:info@wfast.de)).

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for
copyright information.
