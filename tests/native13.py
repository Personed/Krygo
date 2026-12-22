"""Managed-value direct encoders. Each CI host runs its own executable."""
import os
from pathlib import Path
import struct
import subprocess
import tempfile

from direct import CLI, LOCAL, ROOT, verify_macho

PROGRAM = r'''
struct Driver { name: String, number: Int }
struct Entry { driver: Driver, scores: List<Int>, fastest: Option<Int> }

fn new_driver(id: Int) -> Driver {
    return Driver(number: id, name: "José {id} 🏁")
}
fn new_entry(id: Int) -> Entry {
    return Entry(scores: [1, 2, 3], fastest: Some(5), driver: new_driver(id))
}
fn detail(entry: Entry) -> String {
    let n = entry.fastest.unwrap_or(-1)
    return "{entry.driver.name} {n}"
}
fn get_entry(id: Int) -> Result<Entry, String> {
    if id < 0 { return Err("negative") }
    return Ok(new_entry(id))
}
fn line(id: Int) -> Result<String, String> {
    let entry = get_entry(id)?
    return Ok(detail(entry))
}
fn first(xs: List<String>) -> Option<Int> {
    let head = xs[0]?
    return Some(len(head))
}
fn trace() -> Int uses Console { print("fallback") return 13 }
fn main() uses Console {
    let line1 = line(1)
    print(line1.unwrap_or("bad"))
    print(line(-1).is_ok())
    assert_eq(line(-1), Err("negative"))
    assert_eq(get_entry(1), Ok(new_entry(1)))
    assert(get_entry(1) != get_entry(2))
    match get_entry(-10) {
        Ok(entry) => { print(entry.driver.number) }
        Err(msg) => { print(msg + "!") }
    }
    print(first(["á🏁👤"]).unwrap_or(trace()))
    assert(first(["test"]).is_some())
    assert_eq(first([]), None)
    var xs: List<String> = []
    xs = push(xs, "α")
    let saved = xs
    xs = push(xs, "β")
    let other = push(saved, "🐲")
    assert_eq(saved, ["α"])
    assert_eq(other, ["α", "🐲"])
    assert_eq(xs, ["α", "β"])
    assert(contains(xs, "β"))
    assert(!contains(xs, "γ"))
    assert_eq(xs[-9223372036854775808], None)
    assert_eq(xs[9223372036854775807], None)
    assert_eq(set(xs, 1, "x"), Some(["α", "x"]))
    assert_eq(set(xs, 2, "x"), None)
    for name in xs {
        print(name)
        xs = push(xs, name)
    }
    assert_eq(xs, ["α", "β", "α", "β"])
    let a: Array<Int, 3> = [2; 3]
    let b = set(a, 2, 4).unwrap_or(a)
    assert_eq(a, [2, 2, 2])
    assert_eq(b, [2, 2, 4])
    for n in b { print(n) }
    var text = "🚀"
    for i in 0..5000 { text = text + "x" }
    assert_eq(len(text), 5001)
    let retained = text
    text = text + text
    assert_eq(len(text), 10002)
    assert_eq(len(retained), 5001)
    assert(text > retained)
    print(match xs[20] { Some(n) => n, None => "missing" })
    var original = "🐍"
    original = original + "x"
    let before = original
    original = original + "y"
    let branch = before + "z"
    assert_eq(original, "🐍xy")
    assert_eq(branch, "🐍xz")
    assert_eq(before, "🐍x")
    assert_eq(before + "", "🐍x")
    assert_eq("a" + before, "a🐍x")
    assert_eq(str(true), "true")
    for n in [-9223372036854775808, -39, -1, 0, 1, 12, 9223372036854775807] {
        let s = str(n)
        assert_eq(parse_int(s), Ok(n))
        print("value: " + s)
    }
    assert_eq(parse_int("-9223372036854775809"), Err("invalid integer"))
    assert_eq(parse_int("9223372036854775808"), Err("invalid integer"))
    assert_eq(parse_int("+3"), Ok(3))
    assert_eq(parse_int(""), Err("invalid integer"))
    assert_eq(parse_int("1x"), Err("invalid integer"))
    let empties: List<Int> = []
    assert(!contains(empties, 3))
    assert_eq(empties, [])
    var times = [11, 22, 33]
    times = set(times, 0, 42).unwrap_or(times)
    let saved_times = times
    times = set(times, 1, 43).unwrap_or(times)
    let saved_option = Some(times)
    times = set(times, 2, 44).unwrap_or(times)
    let longer = push(times, 45)
    times = set(times, -1, 0).unwrap_or(times)
    times = set(times, 0, 46).unwrap_or(times)
    assert_eq(saved_times, [42, 22, 33])
    assert_eq(saved_option, Some([42, 43, 33]))
    assert_eq(longer, [42, 43, 44, 45])
    assert_eq(times, [46, 43, 44])
    var index = 0
    for t in times {
        times = set(times, 1, t).unwrap_or(times)
        if index == 1 { assert_eq(t, 43) }
        index = index + 1
    }
    assert_eq(times, [46, 44, 44])
}

test "direct option snapshots and early return" {
    let entries = [new_entry(12), new_entry(16)]
    assert_eq(entries[1], Some(new_entry(16)))
    assert_eq(line(-2), Err("negative"))
    assert_eq(first([]), None)
}
'''

EXPECTED = """José 1 🏁 5
false
negative!
fallback
3
α
β
2
2
4
missing
value: -9223372036854775808
value: -39
value: -1
value: 0
value: 1
value: 12
value: 9223372036854775807
"""

# These loops cumulatively allocate more than one arena. Check both return
# paths and a scalar tail call in a managed module.
STRESS = """
fn tail(n: Int, a: Int, b: Int) -> Int {
    if n == 0 { return a * 10 + b }
    return tail(n - 1, b, a)
}
fn count(i: Int) -> Int {
    let xs = [i; 8192]
    if i < 700 { return xs[0].unwrap_or(0) }
    return xs[8191].unwrap_or(0)
}
fn main() uses Console {
    var total = 0
    for i in 0..1200 {
        let items = [i; 8192]
        assert_eq(items[8000], Some(i))
        total = total + count(i)
    }
    print(total)
    print(tail(500001, 3, 8))
}
"""

LIMIT = """
fn main() uses Console {
    var text = "x"
    for i in 0..26 { text = text + text }
    print(len(text))
}
"""

ARENA = 64 << 20


def check_layout(target, data):
    if target == "elf":
        count, = struct.unpack_from("<H", data, 56)
        loads = []
        for index in range(count):
            kind, flags, _, _, _, size, memory = struct.unpack_from(
                "<II5Q", data, 64 + 56 * index)
            if kind == 1:
                assert flags & 3 != 3
                loads.append((flags, size, memory))
        assert (6, 0, ARENA) in loads
    elif target == "pe":
        header, = struct.unpack_from("<I", data, 60)
        count, = struct.unpack_from("<H", data, header + 6)
        found = False
        for index in range(count):
            start = header + 24 + 240 + 40 * index
            name, size, _, raw = struct.unpack_from("<8sIII", data, start)
            flags, = struct.unpack_from("<I", data, start + 36)
            assert flags & 0xA0000000 != 0xA0000000
            if name.rstrip(b"\0") == b".bss":
                assert (size, raw, flags) == (ARENA, 0, 0xC0000080)
                found = True
        assert found
    elif target == "macho":
        verify_macho(data)
        count, = struct.unpack_from("<I", data, 16)
        start, found = 32, False
        for _ in range(count):
            command, size = struct.unpack_from("<II", data, start)
            if command == 0x19:
                name, addr, memory, _, raw, _, access = struct.unpack_from(
                    "<16s4Q2I", data, start + 8)
                assert access & 6 != 6
                if name.rstrip(b"\0") == b"__DATA":
                    assert memory == raw + ARENA and access == 3
                    found = True
                    end = addr + memory
                if name.rstrip(b"\0") == b"__LINKEDIT":
                    assert found and addr >= end
            start += size
        assert found


def exercise(root):
    def execute(*args, fail=False):
        # Explicit formats and the local native route must both stand alone.
        missing = str(root / "missing-compiler")
        env = dict(os.environ, CC=missing, RUSTC=missing)
        result = subprocess.run(args, cwd=root, env=env, capture_output=True, timeout=90)
        assert (result.returncode != 0) == fail, (args, result.stdout[-300:], result.stderr[-1500:])
        return result.stderr if fail else result.stdout

    def write(name, source):
        (root / name).write_text(source, encoding="utf-8")

    write("values.kg", PROGRAM)
    write("stress.kg", STRESS)
    write("limit.kg", LIMIT)
    for target in ("elf", "pe", "macho", "wasm"):
        paths = []
        for index in range(2):
            path = root / f"values{index}.{target}"
            execute(CLI, "build", "values.kg", "--target", target, "-o", path,
                    "--incremental", "cache")
            paths.append(path)
        data = paths[0].read_bytes()
        assert data == paths[1].read_bytes() and len(data) < ARENA
        check_layout(target, data)
        if target == LOCAL == "macho":
            execute("codesign", "--verify", "--strict", paths[0])

    for target in ["wasm"] + ([LOCAL] if LOCAL else []):
        actual = execute(CLI, "run", "values.kg", "--target", target)
        assert actual == EXPECTED.encode(), (target, actual)
        assert b"1 passed" in execute(CLI, "test", "values.kg", "--target", target)
        assert execute(CLI, "run", "stress.kg", "--target", target) == b"719400\n83\n"
        for case, expected in [("list", 737130486), ("gc", 62040586285), ("inspect", 368503818)]:
            source = ROOT / "benchmarks" / "host" / f"{case}.kg"
            assert execute(CLI, "run", source, "--target", target) == f"{expected}\n".encode()
        failed = execute(CLI, "run", "limit.kg", "--target", target, fail=True)
        assert (b"WebAssembly" if target == "wasm" else b"direct memory limit") in failed, failed
    if LOCAL:
        assert execute(CLI, "run", "values.kg", "--target", "native") == EXPECTED.encode()

    # No console imports or memory export are required for a pure module.
    write("library.kg", """
pub fn width(n:Int)->Int {
    let name = "🏁" + str(n)
    let xs = [name]
    return len(xs[0].unwrap_or(""))
}
""")
    execute(CLI, "build", "library.kg", "--target", "wasm")
    execute("node", "-e", """
const fs = require("node:fs");
const assert = require("node:assert/strict");
const m = new WebAssembly.Module(fs.readFileSync("library.wasm"));
assert.deepStrictEqual(WebAssembly.Module.imports(m), []);
const api = new WebAssembly.Instance(m).exports;
assert.deepStrictEqual(Object.keys(api), ["width"]);
assert.equal(api.width(-12n), 4n);
assert.equal(api.width(1000n), 5n);
""")
    print("Verified direct UTF-8, snapshots, match, memory limits and private Wasm storage")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
    import native14
    with tempfile.TemporaryDirectory() as temp:
        native14.exercise(Path(temp))
