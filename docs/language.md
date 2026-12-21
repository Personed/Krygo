# The Krygo language

Each UTF-8 `.kg` file defines one module. Top-level items include imports, functions, [C declarations](backends.md#calling-c-and-exporting-krygo), records, enums and tests. They can refer to later declarations. See [collections, generics and matching](collections.md), [projects](projects.md) and the [standard library](stdlib.md).

`extern "C" fn award(n: Int) -> Int uses Foreign` declares a symbol supplied by linked code. Every caller must propagate `Foreign`. This effect is only available for direct object generation or a native build with an explicit `--link` input. Foreign code runs with the privileges of its host process.

## Values

| Type | Example | Rules |
| --- | --- | --- |
| `Int` | `-42` | Signed 64-bit decimal integer. Arithmetic checks for overflow, including optimized builds. Division truncates toward zero. |
| `Float` | `4.25` | Double precision. Literals need digits on each side of the decimal point. Supports IEEE floating-point division. |
| `Bool` | `true`, `false` | Used in conditions and logical operations |
| `String` | `"Café"` | UTF-8. Equality compares exact contents. |
| `Unit` | `print(1)` | The result of a procedure. Cannot be stored in a binding or field. |

No implicit numeric conversions occur. The compiler infers local types and verifies any explicit annotation. Arguments, bindings and fields have value semantics. Copying a string or record can allocate in the bootstrap backend.

```rust
struct Finish {
    driver: String,
    place: Int,
}

fn describe(result: Finish) -> String {
    return "{result.driver} finished in position {result.place}"
}

test "named fields" {
    let finish = Finish(place: 2, driver: "Maya")
    assert_eq(describe(finish), "Maya finished in position 2")
}
```

Record fields are immutable. Supply each field once by name, in any order. Two record types remain distinct even if their fields match. Direct by-value cycles are rejected. A list or map can break a size cycle.

## Names and strings

Identifiers start with an ASCII letter or underscore and continue with letters, digits or underscores. Names are case sensitive. The keywords are `fn`, `uses`, `let`, `var`, `if`, `else`, `while`, `for`, `in`, `return`, `true`, `false`, `struct`, `test`, `pub`, `import`, `enum` and `match`. Use `//` for line comments. A semicolon after a statement is optional. Spaces and line breaks separate tokens.

Strings support `\n`, `\r`, `\t`, `\"` and `\\`. Interpolate a scalar binding or a field path with `{name}` or `{item.name}`. Double literal braces as `{{` and `}}`. Bind a computed expression to a local before interpolating it.

## Functions and effects

A function with no declared result returns `Unit`. A function with a value result must explicitly return a value on every path. The checker treats a loop as potentially empty. Function calls take positional arguments. `main` takes no arguments and returns `Unit`. Libraries and pure tests can omit `main`.

```rust
fn read_time() -> Int uses Clock {
    return now_ms()
}

fn main() uses Console, Clock {
    print(read_time())
}
```

An omitted `uses` list means the function has no declared external effects. `Console`, `Clock`, `Env`, `FileRead`, `FileWrite`, `Network` and `Listen` are checked separately. Environment, file and network operations also require [runtime grants](stdlib.md). Every caller must cover all declared effects of its callee, including calls in branches. The effect checker accepts a superset. Assertions can fail and integer arithmetic can trap in any function. A pure function may still diverge. The effect declarations are checked language contracts. They do not sandbox a native process.

| Built-in | Result | Effect | Behavior |
| --- | --- | --- | --- |
| `print(value)` | `Unit` | Console | Writes one scalar followed by a newline |
| `input()` | `String` | Console | Reads one line, removing LF or CRLF. EOF is an error. |
| `now_ms()` | `Int` | Clock | Returns milliseconds since the Unix epoch |
| `len(text)` | `Int` | None | Counts Unicode scalar values |
| `str(value)` | `String` | None | Formats a scalar |
| `assert(condition)` | `Unit` | None | Stops the program if the condition is false |
| `assert_eq(a, b)` | `Unit` | None | Checks two values of the same type and reports a difference |

The [host runtime](backends.md#native-applications) implements console, clock and file effects, [portable replay](1.2.md), UTF-8, collections, JSON and math. The default Rust runtime also implements tasks and network effects. Backend selection happens after type and effect checking.

The [native HTTP server](server.md) requires `Listen` and all effects declared by its handler. Workers passed to `spawn` and `map` must be pure. [Task batches](concurrency.md) also allow `FileRead`, `Network` and `Clock` when declared by the caller. The compiler checks these rules even if the caller already has other permissions.

## Control flow

`let` bindings are immutable. Use `var` for reassignment. Inner scopes can shadow an outer name. The checker rejects duplicate bindings in the same scope. Parameters and loop indices are immutable.

```rust
fn score(laps: Int) -> Int {
    var total: Int = 0
    for i in 0..laps {
        if i == 0 {
            total = total + 20
        } else {
            total = total + 10
        }
    }
    return total
}

test "first lap bonus" {
    assert_eq(score(3), 40)
}
```

`for i in start..end` evaluates both integer bounds once and excludes the upper bound. `while condition` repeats while the condition is true. Conditions for `if`, `else if` and `while` must be `Bool`. Only expressions returning `Unit` may stand alone as statements. Test bodies use `test "name" { ... }` and have no effects. The test runner visits dependencies once, then runs tests in declaration order within each module. Use [collection loops](collections.md) to visit elements or map keys.

## Operators

In decreasing precedence, postfix field access, indexing and `?` come first, then unary `!` and `-`, then the binary groups below. Binary operators associate to the left. Parentheses override precedence. Arguments evaluate left to right.

| Operators | Operands |
| --- | --- |
| `*`, `/`, `%` | Same numeric type |
| `+`, `-` | Same numeric type. Addition also concatenates strings. |
| `<`, `<=`, `>`, `>=` | Matching numbers or matching strings |
| `==`, `!=` | Two values of the same type including records |
| `&&` | Boolean, short-circuiting |
| `\|\|` | Boolean, short-circuiting |

The parser caps expression height and syntactic nesting at 64 and reports E013 for excessive depth. Source lines and columns start at one. Columns count Unicode scalar values.
