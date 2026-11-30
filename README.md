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

Indentation has no syntactic meaning. Variables, expressions, conditions,
functions, and a type system are not implemented yet.

## Example

```text
repete 3
    scribe "Salve"
finis

scribe "Finis"
```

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

```

## Author

Copyright 2026 Wilhelm Fast ([info@wfast.de](mailto:info@wfast.de)).

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for
copyright information.
