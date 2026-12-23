# Services and standard modules in 1.4

The default Rust backend supports seven new modules. Each has a pure API that works in tests and in [parallel handlers](server.md#parallel-handlers). Imports can use aliases.

## Reproducible data and parameterized tests

Save this example as `samples.kg` and run `krygo test samples.kg`.

```rust
import std::random
import std::uuid
import std::testing
import std::regex as re
import std::csv
import std::url

fn valid_sample(seed: Int) -> Bool {
    let n = random::range(seed, 0, 100).unwrap_or(-1)
    let id = uuid::from_seed(seed)
    return n >= 0 && n < 100 && uuid::parse(id) == Ok(id)
}

test "seeded values" {
    assert_eq(testing::cases([0, 1, -1, 17], valid_sample), Ok(4))
    assert_eq(random::next(17), -9186087665489710237)
    assert_eq(random::range(17, -3, 5), Ok(0))
}

test "table of request paths" {
    let rows = [["/times", "São Paulo"], ["/names", "a,b"]]
    let encoded = csv::stringify(rows).unwrap_or("")
    assert_eq(csv::parse(encoded), Ok(rows))
    let path = url::path("https://example.com/times?zone=UTC").unwrap_or("")
    assert_eq(re::is_match("^/[a-z]+$", path), Ok(true))
    assert_eq(url::decode(url::encode("São Paulo")), Ok("São Paulo"))
}
```

| Call | Result |
| --- | --- |
| `random::next(seed: Int)` | An `Int` obtained by applying the SplitMix64 mixer to the advanced seed. Pass the result as the next seed to form a repeatable sequence. |
| `random::range(seed, low, high)` | `Result<Int, String>` from the half-open interval `low <= n < high`. An empty interval returns an error. Uses rejection sampling. |
| `uuid::from_seed(seed: Int)` | A deterministic, lowercase version 8 UUID string with the RFC variant. |
| `uuid::parse(text)` | `Result<String, String>` with lowercase hexadecimal digits. Checks the 8-4-4-4-12 syntax and accepts any version. |
| `testing::cases(items, predicate)` | `Result<Int, String>` with the number of inputs on success. The error for a failure at the second input is `"case 2 failed"`. |

Seeds are explicit 64-bit inputs. Equal inputs produce the same values across platforms and replay. Use these functions for fixtures and simulations. They provide no secret randomness or uniqueness guarantee.

Pass a named, non-generic, pure function of type `fn(T) -> Bool` as the predicate for a `List<T>`. All cases run under the same bounded scheduler as `task::map`. The first false result in input order determines the one-based case number. An empty list succeeds with `Ok(0)`. Assertion failures inside the predicate still stop the program.

## Regular expressions

`regex::is_match(pattern, input)` returns `Result<Bool, String>`. `regex::find(pattern, input)` returns `Result<Option<String>, String>` with the longest match at the earliest position. For example, `regex::find("a|ab+", "Xabbb!")` yields `Ok(Some("abbb"))`. A successful empty match is `Some("")`. An absent match is `None`.

- A literal or `.` consumes one Unicode scalar. The dot excludes LF. The anchors `^` and `$` match the beginning and end of the whole input.
- Use `(...)` for grouping, `|` for alternatives, `*`, `+` and `?` for repetition and `[a-z]` or `[^a-z]` for character classes.
- Escape punctuation with a backslash. The engine recognizes `\d` for ASCII digits, `\w` for ASCII letters, digits or underscore, `\s` for Unicode whitespace and `\n`, `\r`, `\t` for control characters. Double each backslash in a Krygo string, as in `"^p\\d+$"`.
- Captures, backreferences, lookaround and counted repetitions are unsupported. Invalid syntax and excessive work return an error.

The matcher tracks a finite set of active states. It limits patterns to 2,048 bytes and 64 levels of grouping, inputs to 1 MiB and the product of the two byte lengths to 33,554,432.

## CSV and URL components

| Call | Result |
| --- | --- |
| `csv::parse(text)` | `Result<List<List<String>>, String>` for comma-separated rows with LF or CRLF line endings. |
| `csv::stringify(rows)` | `Result<String, String>` with CRLF after every row. |
| `url::encode(text)` | A UTF-8 percent-encoded component. ASCII letters, digits and `-._~` pass through. |
| `url::decode(text)` | `Result<String, String>` with strict percent and UTF-8 validation. A plus sign remains a plus sign. |
| `url::origin(value)`, `url::path(value)`, `url::query(value)` | `Result<String, String>` with the requested part of an HTTP or HTTPS URL. |

CSV preserves quoted newlines, doubled quotes and empty fields. Rows may differ in width. An empty document has zero rows and a blank line has one empty field. Serialization rejects a row with no fields. Both directions limit the CSV document to 1 MiB and 65,536 fields.

The URL helpers use the same origin syntax as [outbound requests](stdlib.md#outbound-requests). They accept at most 8,192 bytes and reject credentials, fragments, backslashes, whitespace and controls. The path defaults to `/` and the query defaults to the empty string. Both remain escaped. Split a path or query into components before decoding to preserve encoded separators.

## Grouped tasks

```rust
import std::task
import std::sync

fn score(x: Int) -> Int {
    if task::cancelled() { return 0 }
    return x * x
}

test "joins follow the input order" {
    let jobs = [task::spawn(score(3)), task::spawn(score(2))]
    assert_eq(sync::join_all(jobs), [9, 4])
    assert_eq(sync::join_all(jobs), [9, 4])
}
```

`sync::join_all`, `sync::cancel_all` and `sync::cancel_and_join` accept a `List<Task<T>>`. See [cooperative cancellation](concurrency.md#cooperative-cancellation) for result ordering, propagation to descendants and the lifetime of handles.
