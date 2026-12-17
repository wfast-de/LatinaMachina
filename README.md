# LatinaMachina

LatinaMachina is an experimental interpreted programming language whose syntax
and language concepts are intended to draw inspiration from Latin grammar.

The interpreter is written in Rust. LatinaMachina source files are parsed and
executed directly; they are not currently compiled into native executables.

## Status

The language currently supports:

- output with `scribe`;
- inferred and explicit data declarations with `sit`;
- type-safe reassignment with `fit`;
- `numerus`, `textus`, `veritas`, `nihil`, and collections;
- conditional branches with `si`, `sin`, and `alioquin`;
- arithmetic expressions with `+`, `-`, `*`, `/`, unary `-`, and parentheses;
- comparisons and the logical operators `et`, `vel`, `aut`, and `non`;
- fixed repetitions, inclusive number ranges, and collection iteration;
- nested blocks and access to current and prior loop values;
- collection construction and mutation with `sint`, `fiunt`, and `adde`;
- loop control with `praeteri` and `exi`.

Keywords are lowercase and data identifiers begin with an uppercase letter.
Names are case-sensitive. Indentation has no syntactic meaning.

Function declarations and user input are not defined yet.

## Example

```text
Aetas sit 40
Nomen sit "Marcus"
Activus sit verum

si Aetas >= 18 et Activus
    scribe "Salve"
alioquin
    scribe "Accessus negatus"
finis

repete ab 1 ad 3
    scribe Pars
finis
```

## Data declarations

Data is declared with `sit` ("let it be"); no explicit type annotation is
required:

```text
Aetas sit 40
Temperatura sit 36.5
Nomen sit "Marcus"
Activus sit verum
Absens sit falsum
Vacuum sit nihil
```

All numbers, including literals such as `5` and `40`, have the type `numerus`
and are stored as floating-point values. Strings have the type `textus`,
`verum` and `falsum` have the type `veritas`, and `nihil` represents no value.
The types `integer` and `littera` do not exist.

The primitive type may also be written explicitly:

```text
Aetas numerus sit 40
Nomen textus sit "Marcus"
Activus veritas sit verum
```

Declarations accept literals, existing data references, and active loop values.
Collections use the plural `sint` ("let them be"):

```text
Numeri sint 10 20 30
Nomina sint "Marcus" "Julia" "Anna"
Vacua sint
```

## Reassignment

`fit` ("becomes") changes an existing value:

```text
Aetas sit 40
Aetas fit 41
```

The data must already exist and the new value must have the same type. This
makes declaration, change, and comparison distinct:

```text
Aetas sit 40
Aetas fit 41

si Aetas aequalis 41
    scribe "Recte"
finis
```

- `sit` introduces the initial state;
- `fit` changes the state;
- `aequalis` compares values.

Collections follow the same distinction in the plural. `sint` declares the
collection, while `fiunt` replaces all of its elements:

```text
Numeri sint 1 2 3
Numeri fiunt 10 20 30
adde 40 ad Numeri
```

The language deliberately does not accept `est` or `sunt` as declaration
aliases. The grammatical system is:

| Purpose | Singular | Plural |
| --- | --- | --- |
| declaration | `sit` | `sint` |
| reassignment | `fit` | `fiunt` |

## Arithmetic expressions

The four basic arithmetic operators work with `numerus` values:

```text
Summa sit 10 + 5
Differentia sit 10 - 5
Productum sit 10 * 5
Quotiens sit 10 / 5
Negativus sit -10
```

Multiplication and division bind more strongly than addition and subtraction.
Parentheses may override that order:

```text
Primum sit 1 + 2 * 3
Secundum sit (1 + 2) * 3
```

Expressions can be used in declarations, reassignments, output, conditions,
collections, `adde`, and loop bounds:

```text
Initium sit 1
Finis sit 10

repete ab Initium + 1 ad Finis - 1
    scribe Pars * 2
finis
```

Division produces floating-point results. Division by zero and non-finite
results are language errors.

## Conditions and logical operators

Conditions may contain comparisons and four Latin logical operators:

| Operator | Meaning | Result |
| --- | --- | --- |
| `et` | AND | true when both operands are true |
| `vel` | inclusive OR | true when at least one operand is true |
| `aut` | exclusive OR (XOR) | true when exactly one operand is true |
| `non` | NOT | reverses a truth value |

```text
si Aetas >= 18 et Activus
    scribe "Adult and active"
finis

si Administrator vel Moderator
    scribe "At least one role is active"
finis

si non Gesperrt
    scribe "Account is available"
finis
```

Operator precedence from strongest to weakest is unary `non` and `-`, `*` and
`/`, `+` and `-`, comparisons, `et`, `aut`, then `vel`. Parentheses override
this order. Both `et` and `vel` use short-circuit evaluation.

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
