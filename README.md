# LatinaMachina

LatinaMachina is an experimental interpreted programming language whose syntax
and language concepts are intended to draw inspiration from Latin grammar.

The interpreter is written in Rust. LatinaMachina source files are parsed and
executed directly; they are not currently compiled into native executables.

## Status

The language currently supports:

- output with `dic`;
- line-oriented user input with `accipe`;
- dynamic and explicitly typed data declarations with `sit`;
- reassignment with `fit`, including conditional values;
- `numerus`, `textus`, `veritas`, `functio`, `nihil`, and collections;
- conditional branches with `si`, `sin`, and `alioquin`;
- arithmetic expressions with `+`, `-`, `*`, `/`, unary `-`, and parentheses;
- comparisons and the logical operators `et`, `vel`, `aut`, and `non`;
- fixed repetitions, inclusive number ranges, and collection iteration;
- contextual collecting loops after `sint` and `fiunt`;
- nested blocks and access to current and prior loop values;
- collection construction and mutation with `sint`, `fiunt`, and `adde`;
- loop control with `praeteri` and `exi`;
- first-class functions with inferred or explicit parameters, return types, and recursion.

Keywords and invoked function identifiers are lowercase; data identifiers,
function references, and function parameters begin with an uppercase letter.
For example, `additio` invokes the function while `Additio` denotes the
function itself. These paired forms share one name, so a separate datum named
`Additio` cannot coexist with the function `additio`. Like Python, indentation
defines blocks. A block may use any positive number of spaces, but all
statements at the same level must use exactly the same indentation. Tabs are
not allowed. The former `finis` keyword no longer exists.

## Comments

`#` starts a comment that continues to the end of the line. It may appear on
its own or after code. A `#` inside a string remains part of that string:

```text
# a comment on its own line
Aetas sit 40 # a comment after code
Signum sit "#"
```

A `#` on a line by itself starts a multiline comment. Its indented body is
ignored until the indentation returns to the level of the `#`:

```text
#
    This entire indented section is ignored.
    Its contents do not need to be valid LatinaMachina syntax.
dic "Salve"
```

## Example

```text
Aetas sit 40
Nomen sit "Marcus"
Activus sit verum

si Aetas >= 18 et Activus
    dic "Salve"
alioquin
    dic "Accessus negatus"

repete ab 1 ad 3
    dic Pars
```

## Input

`accipe` ("receive!") reads one line from standard input and returns it as
`textus`:

```text
dic "Quod nomen tibi est?"
Nomen textus sit accipe
dic Nomen
```

The line ending is removed, while all other characters are preserved. An empty
line returns an empty text; end of input returns `nihil`. Input is never parsed
automatically as a number or truth value. As with other functions, `Accipe` is
the function reference and may be stored or passed as a value:

```text
Lector functio sit Accipe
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

Declarations accept literals, existing data references, active loop values, and
expressions. Without an explicit type annotation, the value is dynamic and may
later change its type. An explicit annotation keeps the declared type:

```text
Datum sit 40
Datum fit "quadraginta"

Aetas numerus sit 40
Aetas fit 41
```

`nihil` represents the temporary absence of a value and is allowed even when a
type was declared explicitly.

Collections use the plural `sint` ("let them be"):

```text
Numeri sint 10 20 30
Nomina sint "Marcus" "Julia" "Anna"
Vacua sint
```

`dic` displays a complete collection in round parentheses. Text elements retain
their quotation marks, and nested collections are rendered recursively:

```text
Mixta sint 10 "Marcus" verum nihil
dic Mixta
# (10, "Marcus", verum, nihil)
```

`numera` returns the number of elements and is an ordinary first-class
function. `Numera` denotes its function value:

```text
Copia numerus sit numera Mixta
dic Copia
# 4
```

A collection followed by one index returns the element at that position. Indexes
start at zero:

```text
Numeri sint 10 20 30
IndexElectus sit 1

Primum sit Numeri 0
Secundum sit Numeri IndexElectus
```

The index must be a non-negative integer within the collection. An invalid index
is a runtime error rather than `nihil`, because `nihil` may itself be a valid
collection element. In a nested invocation, `cum` or parentheses bind the index
to the collection:

```text
dic Numeri cum 0
dic (Numeri 0)
```

Without either form, `dic Numeri 0` passes both values to `dic` and therefore
reports an arity error.

## Reassignment

`fit` ("becomes") changes an existing value:

```text
Aetas sit 40
Aetas fit 41
```

The data must already exist. Dynamically declared data may change type; an
explicitly declared type is checked on every reassignment. This makes
declaration, change, and comparison distinct:

```text
Aetas sit 40
Aetas fit 41

si Aetas aequalis 41
    dic "Recte"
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

An indexed element is singular, so `fit` replaces only that element:

```text
Nomina sint "Marcus" "Anna"
Copia sit Nomina

Nomina 0 fit "Julia"
```

After this change, `Nomina 0` is `"Julia"`, while `Copia 0` remains
`"Marcus"`. Collections are values with copy semantics rather than shared
objects.

`tolle` removes one indexed element. Later elements shift one position to the
left, while copies remain independent:

```text
tolle Nomina 1
```

Collections are compared structurally with the existing `aequalis` and
`inaequalis` operators. Equal collections have the same length, order, and
recursively equal elements:

```text
Prima sint 10 20 30
Secunda sint 10 20 30

si Prima aequalis Secunda
    dic "Aequales"
```

The language deliberately does not accept `est` or `sunt` as declaration
aliases. The grammatical system is:

| Purpose | Singular | Plural |
| --- | --- | --- |
| declaration | `sit` | `sint` |
| reassignment | `fit` | `fiunt` |

## Conditional values

`si` produces a value when it occurs anywhere inside an expression assigned by
`sit` or `fit`:

```text
Aetas sit 20
Status sit si Aetas >= 18 "adultus" alioquin "minor"
dic Status
```

The selected branch becomes the new value. `sin` is supported as usual. If
`alioquin` is absent and no condition matches, the result is `nihil`:

```text
Status textus sit si Aetas >= 18
    "adultus"
```

With an explicit type annotation, every possible branch is checked before the
condition is evaluated. `nihil` remains valid as an absent value. Outside a
`sit` or `fit` value position, `si` remains a normal control statement and does
not produce a value.

Because the conditional form is an expression, it can also participate in a
larger calculation:

```text
A sit 1 + si verum 2 alioquin 3
```

Here the condition yields `2`, so `A` becomes `3`.

Conditional values may still be written across multiple indented lines when
that is easier to read:

```text
Status sit si Aetas >= 18
    "adultus"
alioquin
    "minor"
```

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
    dic Pars * 2
```

Division produces floating-point results. Division by zero and non-finite
results are language errors.

## Collecting loops

Directly after plural `sint` or `fiunt`, `repete` collects the value of the
last expression from every completed iteration:

```text
Quadrata sint repete ab 1 ad 5
    Pars * Pars

Quadrata fiunt repete ab 6 ad 8
    Pars * Pars
```

This contextual form is available for fixed counts, inclusive ranges, and
collections. A standalone `repete` remains a control statement and does not
create a collection. Collected elements may have different types, and an
explicitly produced `nihil` is retained as a normal element:

```text
Fontes sint 10 "Marcus" verum nihil
Copia sint repete per Fontes
    Pars
```

`praeteri` skips the current element, while `exi` stops and returns everything
collected so far. If no element was collected—because there were no iterations
or every iteration used `praeteri`—the overall result is `nihil`, not an empty
collection. `repete per nihil` consequently performs zero iterations.

The interpreter remembers that a value declared with `sint` is plural even
while its current value is `nihil`. Therefore `adde` materializes its collection
when the first element is added:

```text
Effectus sint repete 0
    1

adde 7 ad Effectus
```

The same operation remains invalid for a singular value declared with `sit`.

## Functions

A lowercase name followed by an indented body defines a function. The value of
the final expression is returned:

```text
additio
    A + B
```

Data identifiers used by the body but not declared locally or available in an
outer scope become implicit parameters. Their order is the order of their first
occurrence. The function above therefore expects `A` followed by `B`.

Arguments follow the function name directly in a simple outer call:

```text
additio 20 22
```

A lowercase function name invokes the function, including when it has no
parameters. Its capitalized partner is the function value:

```text
Valor sit responsum
Referentia functio sit Responsum
```

The first line invokes `responsum` and stores its result. The second stores a
reference to the function. This rule also applies to built-in functions:
`dic` writes one value and returns `nihil`, while `Dic` is its function value.

`cum` explicitly binds following arguments to a nested function. It is optional
for the outer call but required when the nested grouping would otherwise be
ambiguous:

```text
dic additio cum 20 22
dic additio cum (A + 1) (B * 2)
```

Without `cum`, all values belong to the outer function. Consequently,
`dic additio 20 22` passes three arguments to `dic` and reports an arity
error. This same rule allows an uncalled function to be passed naturally:

```text
applica Additio 20
```

Here `Additio` is the first argument of `applica`; it is not invoked. Multiple
marked nested calls are reduced from the inside out according to their arity.
Ordinary parentheses remain available for grouping complex expressions.

Parameters and their types may instead be declared explicitly with `accipit`:

```text
additio A numerus et B numerus accipit
    A + B
```

A collection parameter uses the nominative type form `collectio`:

```text
primum Elementa collectio accipit
    Elementa 0

Numeri sint 10 20 30
Valor sit primum Numeri
```

Here `Elementa` refers to the collection passed as `Numeri`, so `Valor` becomes
`10`. Passing a number or text instead reports a parameter type error.

An explicit signature disables implicit parameters, allowing unknown data names
in the body to be reported as errors. The optional `reddit` clause declares the
return type:

```text
additio A numerus et B numerus accipit et numerum reddit
    A + B
```

Collection returns use the corresponding accusative form:

```text
identitas Elementa collectio accipit et collectionem reddit
    Elementa
```

This follows the same nominative/accusative distinction as the other explicit
types:

| Parameter type | Return type before `reddit` |
| --- | --- |
| `numerus` | `numerum` |
| `textus` | `textum` |
| `veritas` | `veritatem` |
| `functio` | `functionem` |
| `collectio` | `collectionem` |

Without `reddit`, the result type remains dynamic.
`redde` returns a value before the end of the body:

```text
absolutum numerum reddit
    si A < 0
        redde -A

    A
```

A function with no implicit or explicit parameters is evaluated anew on every
invocation. When nested, its invocation is written with a bare `cum`, such as
`dic responsum cum`. Functions may invoke themselves recursively.

Functions are ordinary values of type `functio`. They can be assigned to data,
stored in collections, passed as parameters, returned with `redde`, and invoked
through a data reference. This includes the built-in function `Dic`:

```text
incrementum X numerus accipit et numerum reddit
    X + 1

applica Operatio functio et X numerus accipit et numerum reddit
    Operatio X

Operatio functio sit Incrementum
Operationes sint Incrementum
Emissiones sint Dic

dic Operatio cum 41
dic applica cum Incrementum 41

repete per Emissiones
    Pars "Salve"
```

`functionem reddit` declares a function result. Returned named functions retain
their identity; closures that capture a finished local function scope are not
defined yet.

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
    dic "Adult and active"

si Administrator vel Moderator
    dic "At least one role is active"

si non Gesperrt
    dic "Account is available"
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

Pass the LatinaMachina source file to the interpreter:

```console
latinamachina examples/arithmetic.latina
```

When a source file is supplied, `accipe` reads from standard input. Input can
therefore be entered interactively or piped into the program:

```powershell
"Marcus" | latinamachina programm.latina
```

When running through Cargo, place the path after `--`:

```console
cargo run --quiet -- examples/arithmetic.latina
```

Without a file argument, the interpreter continues to read the program from
standard input. In this mode that stream is consumed as source code, so a later
`accipe` reaches end of input and returns `nihil`. On Linux, macOS, or Git Bash:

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
