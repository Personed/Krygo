"""Direct v1.4 conformance with both host compilers unavailable."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from direct import CLI, LOCAL, ROOT, verify_macho

VALUES = '''
struct Registry<K: Key, V> { items: Map<K, V> }
enum Edit<T> { Empty, Insert(T), Replace(T, T) }

fn lookup<K: Key, V>(r: Registry<K, V>, key: K) -> Option<V> {
    return r.items[key]
}
fn change<T>(before: Option<T>, after: T) -> Edit<T> {
    return match before {
        Some(old) => Replace(old, after),
        None => Insert(after)
    }
}
fn choose<T>(n: Int, one: T, two: T) -> T {
    if n == 0 { return one }
    return choose(n-1, two, one)
}
fn main() uses Console {
    var m = {"λ": 3, "é": 2, "a": 1, "é": 9}
    assert_eq(keys(m), ["a", "é", "λ"])
    assert_eq(values(m), [1, 9, 3])
    assert_eq(m, {"a": 1, "λ": 3, "é": 9})
    assert(!contains(m, "missing"))
    let initial = m
    m = put(m, "z", 5)
    m = put(m, "a", m["a"].unwrap_or(-1) + 1)
    let kept = Registry(items: m)
    m = remove(m, "é")
    m = remove(m, "missing")
    assert_eq(keys(initial), ["a", "é", "λ"])
    assert_eq(lookup(kept, "é"), Some(9))
    assert_eq(m, {"a": 2, "λ": 3, "z": 5})
    var seen: List<String> = []
    for key in m {
        seen = push(seen, key)
        m = remove(m, key)
    }
    assert_eq(seen, ["a", "z", "λ"])
    assert_eq(m, {})
    let bools = {true: "yes", false: "no"}
    let nested = Registry(items: {42: [bools]})
    assert_eq(lookup(nested, 42), Some([{false: "no", true: "yes"}]))
    assert_eq(lookup(nested, 0), None)
    assert_eq(keys(bools), [false, true])
    let low = -9223372036854775808
    let high = 9223372036854775807
    assert_eq(keys({high: 7, 0: 8, low: 9}), [low, 0, high])
    let update = change(Some(kept), Registry(items: m))
    assert_eq(update, Replace(kept, Registry(items: m)))
    assert(update != Insert(kept))
    assert_eq(change(None, 3), Insert(3))
    assert_eq(change(Some("old"), "new"), Replace("old", "new"))
    assert_eq(choose(101, initial, m), {})
    assert_eq(choose(102, 8, 9), 8)
    match update {
        Empty => { assert(false) }
        Insert(entry) => { assert(false) }
        Replace(a, b) => { assert_eq(a, kept) assert_eq(b.items, {}) }
    }
    let text = trim("　      🏁á  　")
    assert_eq(text, "🏁á")
    assert_eq(len(text), 2)
    assert_eq(trim(" 　 "), "")
    assert_eq(split(text, ""), ["", "🏁", "á", ""])
    assert_eq(split("", ""), ["", ""])
    assert_eq(split("", ","), [""])
    assert_eq(split("a🏁b🏁🏁", "🏁"), ["a", "b", "", ""])
    assert_eq(split("abababa", "aba"), ["", "b", ""])
    assert_eq(split("éaébcéc", "ébc"), ["éa", "éc"])
    print("ok")
}
'''

# The old view must live before and after the million-overwrite loop.
# The other two loops read a prior value or publish one conditionally.
LIFETIMES = '''
fn main() uses Console {
    var last = "start" + str(7)
    let saved = [last]
    for i in 0..1000000 { last = "Piloto {i}" }
    assert_eq(saved[0], Some("start7"))
    print(last)
    var prior = last
    var keep = last
    var optional = "literal"
    var outside = last
    for i in 0..1000000 {
        prior = last
        last = "later {i}"
        if i == 100 { keep = last }
        if i == 310 { optional = "" }
        if i < 0 { outside = prior }
    }
    assert_eq(outside, "Piloto 999999")
    assert_eq(optional, "")
    assert_eq(prior, "later 999998")
    assert_eq(keep, "later 100")
    var n = 0
    while last != "step 250" {
        last = "step {n}"
        n = n+1
    }
    assert_eq(n, 251)
    assert_eq(keep, "later 100")
    print(last)
}
'''

GROW = '''
fn main() uses Console {
    let xs = [7; 65000]
    print(xs[64999].unwrap_or(0))
}
'''


def exercise(root):
    def execute(*args, fail=False, **settings):
        missing = str(root / "missing-compiler")
        env = dict(os.environ, CC=missing, RUSTC=missing)
        env.update(settings)
        result = subprocess.run(args, cwd=root, env=env, capture_output=True, timeout=90)
        assert (result.returncode != 0) == fail, (args, result.stdout[-300:], result.stderr[-1500:])
        return result.stderr if fail else result.stdout

    def write(name, source):
        (root / name).write_text(source, encoding="utf-8")

    write("values14.kg", VALUES)
    write("memory.kg", LIFETIMES)
    write("grow.kg", GROW)
    write("unused.kg", '''
fn removed() uses Console { print("unreachable_marker") }
pub fn answer() -> Int { return 42 }
''')
    vertice = ROOT / "examples" / "vertice"
    for module in ("calendar", "championship", "commands"):
        shutil.copyfile(vertice / f"{module}.kg", root / f"{module}.kg")
    commands = (vertice / "season.txt").read_text(encoding="utf-8").splitlines()
    orders = ", ".join(f'"{line}"' for line in commands if line not in ("save", "end"))
    write("season.kg", '''
import championship
import commands
fn main() uses Console {
    var db = fresh()
    for command in [ORDERS] {
        let result = execute(db, command)
        assert(result.is_ok())
        db = result.unwrap_or(db)
    }
    assert_eq(db.credits, 13350)
    show(db, 0)
}
'''.replace("ORDERS", orders))
    for target in ("elf", "pe", "macho", "wasm"):
        artifact = root / f"season.{target}"
        execute(CLI, "build", "season.kg", "--target", target, "-o", artifact)
        if target == "macho":
            verify_macho(artifact.read_bytes())
        else:
            magic = {"elf": b"\x7fELF", "pe": b"MZ", "wasm": b"\0asm"}[target]
            assert artifact.read_bytes().startswith(magic)

    for target in ["wasm"] + ([LOCAL] if LOCAL else []):
        flags = ["--target", target]
        assert execute(CLI, "run", "values14.kg", *flags) == b"ok\n"
        assert b"8 passed" in execute(CLI, "test", "commands.kg", *flags)
        assert b"3 passed" in execute(CLI, "test", ROOT / "examples" / "collections.kg", *flags)
        result = execute(CLI, "run", "season.kg", *flags).decode()
        assert "1º | me | Você | 68 pts" in result and "Campeão | Você" in result, result
        assert execute(CLI, "run", ROOT / "benchmarks/host/map.kg", *flags) == b"81995244\n"
        out = execute(CLI, "run", "memory.kg", *flags, KRYGO_DIRECT_ARENA_MIB="1",
                      KRYGO_DIRECT_STATS="1")
        stats = re.fullmatch(rb"Piloto 999999\nstep 250\nkrygo direct: peak=(\d+) allocations=(\d+)\n", out)
        assert stats and int(stats[1]) < 200000 and int(stats[2]) >= 2000000, out
        error = execute(CLI, "run", "grow.kg", *flags, KRYGO_DIRECT_ARENA_MIB="0", fail=True)
        assert b"E102" in error and b"KRYGO_DIRECT_ARENA_MIB" in error, error

    execute(CLI, "build", "unused.kg", "--target", "wasm")
    assert b"unreachable_marker" not in (root / "unused.wasm").read_bytes()
    execute(CLI, "build", "grow.kg", "--target", "wasm", KRYGO_DIRECT_ARENA_MIB="1")
    execute("node", "-e", """
const fs = require("node:fs");
const assert = require("node:assert/strict");
const read = filename => new WebAssembly.Module(fs.readFileSync(filename));
const pure = read("unused.wasm");
assert.deepStrictEqual(WebAssembly.Module.imports(pure), []);
assert.equal(new WebAssembly.Instance(pure).exports.answer(), 42n);
const krygo = {write() {}, integer(n) {assert.equal(n, 7n)}};
const {memory, main} = new WebAssembly.Instance(read("grow.wasm"), {krygo}).exports;
assert.equal(memory.buffer.byteLength, 65536);
main();
const grown = memory.buffer.byteLength;
assert.ok(grown >= 520000 && grown < 1048576);
main();
assert.equal(memory.buffer.byteLength, grown);
assert.throws(() => memory.grow(20), RangeError);
""")
    print("Verified direct maps, generics, Vértice season, arena lifetimes and Wasm growth")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
