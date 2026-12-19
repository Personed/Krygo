# Collections, generics and matching

Krygo treats collections as values. Bindings own their logical contents. A function that updates a collection returns a new value. Reassign a `var` to retain the change.

## Lists, arrays and ordered maps

```rust
fn main() uses Console {
    let points: Array<Int, 3> = [25, 18, 15]
    var names: List<String> = []
    names = push(names, "Maya")
    names = names.push("Alex")
    var scores: Map<String, Int> = {}
    for i in 0..len(names) {
        let pilot = names[i].unwrap_or("Guest")
        scores = put(scores, pilot, points[i].unwrap_or(0))
    }
    for name in scores {
        let score = scores[name].unwrap_or(0)
        print("{name} earned {score}")
    }
}

test "updates leave earlier values intact" {
    let lap = [10; 3]
    let changed = set(lap, 1, 9)
    assert_eq(changed.unwrap_or(lap), [10, 9, 10])
    assert_eq(lap[1], Some(10))
    assert_eq(lap[-1], None)
}
```

- `[1, 2]` infers `List<Int>`. In an array context the same literal must match the requested length. `[value; N]` evaluates the item once and repeats it in a fixed array. `N` is a decimal literal from 0 through 65536. `[T]` and `[T; N]` are type shorthands. Large arrays can consume substantial stack space.
- `{"Maya": 25, "Alex": 18}` infers `Map<String, Int>`. All keys share a type and all values share a type. The last value for a repeated key wins. Empty literals need a contextual type.
- Indexing a list or array uses a zero-based `Int`. A map takes its declared key type. `xs[index]` and `get(xs, index)` both return an `Option`. A negative or missing index produces `None`.
- `for x in items` iterates a snapshot. Lists and arrays preserve element order. Maps yield keys in increasing order, with `false` before `true` and strings in lexicographic order. Rebinding a collection inside the loop does not change the iteration.
- Method notation `value.fn_name(args)` passes the receiver as the first argument. `xs.push(x)` returns a list. Use `xs = xs.push(x)` to update a variable.

| Operation | Result |
| --- | --- |
| `len(xs)` | `Int` count of elements, entries or Unicode scalar values |
| `push(list, item)` | A list with one extra element |
| `set(xs, i, item)` | `Some(updated)` for an existing array or list slot, otherwise `None` |
| `put(map, key, item)` | A map with the key inserted or replaced |
| `remove(map, key)` | A map without the specified key. A missing key leaves it unchanged. |
| `contains(xs, item)` | Tests sequence membership or key presence |
| `keys(map)`, `values(map)` | Lists in matching key order |
| `split(text, delimiter)` | `List<String>` preserving empty fields |
| `trim(text)` | A string without leading or trailing whitespace |
| `parse_int(text)` | `Result<Int, String>` for a signed decimal integer |

## Type parameters

```rust
struct Table<K: Key, V> { entries: Map<K, V> }

fn find<K: Key, V>(table: Table<K, V>, key: K) -> Option<V> {
    return table.entries[key]
}

fn first<T>(items: List<T>) -> Option<T> {
    return items[0]
}

test "inference and explicit arguments" {
    let t = Table(entries: {"Maya": 25})
    assert_eq(find(t, "Maya"), Some(25))
    assert_eq(first<Int>([]), None)
}
```

Declare parameters immediately after the name. Calls infer them from the result context and arguments. When a parameter remains unknown, specify all type arguments or supply a binding annotation. Type parameters can be compared for equality, passed and stored. A parameter used as a map key requires `K: Key`. Valid concrete keys are `Int`, `String` and `Bool`. A direct recursive call must preserve its type arguments.

## Enums and exhaustive matching

```rust
enum Finish<T> { Timed(T), Retired, Penalty(T, Int) }

fn elapsed(result: Finish<Int>) -> Option<Int> {
    return match result {
        Timed(ms) => Some(ms),
        Penalty(ms, extra) => Some(ms + extra),
        Retired => None
    }
}

test "payloads are local to an arm" {
    assert_eq(elapsed(Finish::Penalty(50, 2)), Some(52))
    assert_eq(elapsed(Retired), None)
}
```

Construct an enum by variant name or use `Enum::Variant` to disambiguate. Payloads are positional. A pattern binds the whole payload by position. Use `_` to ignore one payload or cover every remaining case. Matching also works on `Bool`. The checker rejects missing cases, duplicate arms, wrong arities and unreachable arms. A value match uses comma-separated expressions with one result type. A statement match can use blocks with explicit returns.

## Absence and recoverable errors

```rust
fn read_score(raw: String) -> Result<Int, String> {
    let n = parse_int(trim(raw))?
    if n < 0 { return Err("negative score") }
    return Ok(n)
}

fn second<T>(values: List<T>) -> Option<T> {
    let x = values[1]?
    return Some(x)
}

test "errors propagate and missing entries have a fallback" {
    assert_eq(read_score("oops"), Err("invalid integer"))
    assert_eq(read_score("-3"), Err("negative score"))
    assert_eq(second([10]).unwrap_or(0), 0)
}
```

`Option<T>` has `Some(T)` and `None`. `Result<T, E>` has `Ok(T)` and `Err(E)`. Postfix `?` extracts the success value or immediately returns the absent/error case. The enclosing function must return the same family with the same error type. Pure test bodies cannot propagate. `is_some` and `is_ok` test success. `unwrap_or(value, fallback)` always evaluates both arguments. Use `match` to evaluate just one branch.

## Projects

`import calendar` loads the sibling file `calendar.kg`. Use `import calendar as cal` to qualify references. [Project imports](projects.md) can also name packages and nested modules. Use `pub fn`, `pub struct` or `pub enum` for declarations intended for import. Visibility requires a direct import. Top-level declaration names and test names must be unique within their module. Qualify ambiguous imported names. Only the root can define `main`. Cycles and duplicate imports are errors.

`krygo check` validates the entire graph, including tests. `krygo test` runs dependencies before their importers, once per file. For a working project, see [Vértice](../examples/vertice/README.md).
