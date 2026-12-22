"""Exercise native executables with Rust unavailable, including Vértice saves."""
import json
import os
from pathlib import Path
import platform
import random
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXT = ".exe" if os.name == "nt" else ""
CLI = ROOT / "target" / "release" / ("krygo" + EXT)
EXAMPLES = ROOT / "examples"
CUP = EXAMPLES / "vertice"

SCALARS = r'''
fn id<A>(x: A) -> A { return x }
fn flip(b: Bool) -> Bool { return !b }
fn adjust(n: Int, up: Bool) -> Int {
    var value = n
    if up { value = value + 2 } else { value = value - 1 }
    return value
}
fn remainder(a: Int, b: Int) -> Int { return a % b }
fn choose(b: Bool, a: Float, other: Float) -> Float {
    if b { return a }
    return other
}
fn number(n: Int, parts: List<String>) -> Int {
    let value = parts[n].unwrap_or("0")
    return parse_int(value).unwrap_or(1)
}
fn main() uses Console {
    assert_eq(adjust(9223372036854775807, false), 9223372036854775806)
    assert_eq(adjust(-9223372036854775808, true), -9223372036854775806)
    assert_eq(remainder(4294967295, 2), 1)
    assert_eq(remainder(4294967296, 3), 1)
    assert_eq(remainder(4294967297, 4294967296), 1)
    assert_eq(remainder(-17, 3), -2)
    assert_eq(remainder(17, -3), 2)
    print(id(-9223372036854775808))
    print(flip(id(false)))
    print(flip(true))
    print(choose(false, 1.5, id(-0.25)))
    print(choose(true, 2.5, 3.0))
    print(number(1, ["bad", "42"]))
    print(number(-1, ["bad"]))
    print(id(input()) != "a")
}
'''

HEAP = r'''
import std::text

struct Pair<A,B> { left:A, right:B }

fn pick(xs:List<String>, i:Int)->Option<String> {
    let x=xs[i]?
    return Some(x+"!")
}
fn step(i:Int)->String uses Console {
    print(i)
    return str(i)
}
fn main() uses Console {
    let order=Pair(right:step(1),left:step(2))
    assert_eq(order.left,"2")
    assert_eq(order.right,"1")
    assert_eq(len("Σ🚗á"),3)
    assert_eq(split("a🚗",""),["","a","🚗",""])
    assert_eq(trim("　olá "),"olá")
    assert_eq(text::replace("ç","","."),".ç.")
    let f=1.5 * -2.0
    assert_eq(f % 2.0,-1.0)
    assert_eq(str(0.125),"0.125")
    assert_eq(str(100000.0),"100000")
    var xs=["old","forever"]
    let saved=xs
    var m:Map<String, List<String>>={"z":saved,"b":xs}
    let snapshot=m
    for i in 0..25000 {
        xs=set(xs,0,"{i}").unwrap_or(saved)
        m=put(m,"a",xs)
        let copy=Pair(left:m,right:xs)
        assert_eq(copy.left["a"],Some(copy.right))
        assert_eq(pick(copy.right,2),None)
    }
    assert_eq(pick(xs,0),Some("24999!"))
    assert_eq(keys(m),["a","b","z"])
    assert_eq(remove(m,"a"),snapshot)
    assert_eq(saved,["old","forever"])
    assert_eq(snapshot["z"],Some(saved))
    print("done")
}
'''

TEXT = r'''
import std::text

fn field() -> List<String> uses Console {
    print("list")
    return [input()]
}
fn index() -> Int uses Console {
    print("index")
    return 0
}
fn fallback() -> String uses Console {
    print("fallback")
    var v = ""
    for i in 0..4000 { v = "other {i}" }
    return v
}
fn number() -> Int uses Console {
    print("number")
    return 123
}
fn main() uses Console {
    let chosen = field()[index()].unwrap_or(fallback())
    assert_eq(chosen, "retained 🚗")
    assert_eq(parse_int(input()).unwrap_or(number()), -9223372036854775808)
    assert_eq(parse_int("9223372036854775808").unwrap_or(99), 99)
    assert_eq(parse_int(" +1").unwrap_or(99), 99)
    assert_eq(parse_int("+17").unwrap_or(99), 17)
    let table = {"key": chosen}
    assert_eq(table["key"].unwrap_or("other"), chosen)
    assert_eq(table["absent"].unwrap_or(chosen), chosen)
    let xs = [chosen]
    assert_eq(xs[-1].unwrap_or("low"), "low")
    assert_eq(xs[1].unwrap_or("high"), "high")
    assert_eq(xs[0], Some(chosen))
    let stored = parse_int("bad")
    assert_eq(stored.unwrap_or(7), 7)
    assert_eq(text::lower("İÇ-HELLO 🚗"), "i̇ç-hello 🚗")
    assert_eq(text::upper("aß-é🚗z"), "ASS-É🚗Z")
    assert_eq(text::upper("ABC 🚗"), "ABC 🚗")
    assert_eq(text::lower(""), "")
    assert_eq(text::replace("a🚗b🚗", "🚗", "元"), "a元b元")
    assert_eq(text::replace("", "", "X"), "X")
    assert_eq(text::replace("aaaaa", "aa", "b"), "bba")
    assert_eq(text::replace("aaaaa", "aa", "ab"), "ababa")
    assert_eq(text::replace("éßé", "é", "ab"), "abßab")
    assert_eq(text::replace("da", "é", "ø"), "da")
    assert_eq(text::replace("ñ", "n", "no"), "ñ")
    assert_eq(split("界x界界","界"), ["","x","",""])
    assert_eq(split("",""), ["",""])
    assert_eq(split("",","), [""])
    assert_eq(split("a","abc"), ["a"])
    assert_eq(text::lines(""), [])
    assert_eq(text::lines("a\r\n\n\r"), ["a","","\r"])
    assert_eq(text::join([], ","), "")
    assert_eq(text::join(["x"], ","), "x")
    assert_eq(text::join(["a","b",""], "🔥"), "a🔥b🔥")
    // A separator with effects must run last, even for an empty list.
    assert_eq(text::join([str(number()), str(index())], fallback()), "123other 39990")
    assert_eq(text::join([], fallback()), "")
    assert_eq(trim("　   　"), "")
    assert_eq(trim("　🚗  🚗　"), "🚗  🚗")
    assert_eq(trim("🚗"), "🚗")
    assert(text::contains("x🚗é", "🚗é"))
    assert(text::contains("", ""))
    assert(!text::contains("abc", "abcde"))
    print(chosen)
    let row = input()
    print(text::join(split(row, ","), "|"))
    print(input())
    print(input())
}
'''

FILES = r'''
import std::fs
fn main() uses FileRead, FileWrite {
    assert(!fs::read("../outside").is_ok())
    assert(!fs::exists("/absolute").is_ok())
    assert(!fs::write("a/../escape","x").is_ok())
    assert(!fs::create("a\\b","x").is_ok())
    assert(!fs::read("bad.txt").is_ok())
    assert(!fs::read("big.txt").is_ok())
    assert(!fs::read("link").is_ok())
    assert(!fs::write("link","x").is_ok())
    assert_eq(fs::create("a/é.txt","olá"),Ok(4))
    assert(!fs::create("a/é.txt","overwrite").is_ok())
    assert_eq(fs::read("a/é.txt"),Ok("olá"))
}
'''


def mixed_collections(run):
    """Model each edit with independent Python snapshots and compare every row."""
    rng = random.Random(74)
    laps, scores, saved, prior = [], {}, [], {}
    stream, expected = [], []

    def get(xs, i, default=0):
        return xs[i] if 0 <= i < len(xs) else default

    for _ in range(12000):
        op, i, v = rng.randrange(10), rng.randint(-12, 52), rng.randrange(-25000, 25000)
        stream.append(f"{op},{i},{v}")
        if op == 0:
            laps.append(v)
        elif op == 1:
            if 0 <= i < len(laps):
                laps[i] = v
        elif op == 2:
            scores[i] = v
        elif op == 3:
            scores.pop(i, None)
        elif op == 4:
            saved, prior = laps.copy(), scores.copy()
        elif op == 5:
            laps, scores = saved.copy(), prior.copy()
        elif op == 6:
            scores[i] = scores.get(i, 0) + v
        elif op == 7:
            if 0 <= i < len(laps):
                laps[i] = scores.get(i, 0)
            else:
                laps = saved.copy()
        elif op == 8:
            laps.append(get(laps, i, -1))
        else:
            saved = laps + [v]
            prior = {**scores, i: v}
        total = sum((k + 3) * value for k, value in scores.items())
        expected.append(f"{len(laps)} {get(laps, i)} {len(saved)} {get(saved, i)} "
                        f"{len(scores)} {total} {len(prior)} {prior.get(i, 0)}")

    data = "\n".join([str(len(stream)), *stream, ""])
    out, stats = run(CLI, "run", ROOT / "tests/host_collections.kg", "--target", "host",
                     stdin=data)
    assert "live=0 " in stats, stats
    for step, (actual, reference) in enumerate(zip(out.splitlines(), expected, strict=True)):
        assert actual == reference, (step, stream[step], actual, reference)
    print(f"Verified {len(stream)} collection edits. {stats.strip()}")


def exercise(root):
    env = dict(os.environ, RUSTC=str(root / "missing-rustc"),
               KRYGO_MEMORY_STATS="1", KRYGO_GC_STATS="1")

    def run(*cmd, stdin="", fail=False):
        data = stdin.encode() if isinstance(stdin, str) else stdin
        proc = subprocess.run(cmd, input=data, capture_output=True, env=env,
                              cwd=root, timeout=120)
        out = proc.stdout.decode().replace("\r\n", "\n")
        errors = proc.stderr.decode(errors="replace")
        assert (proc.returncode != 0) == fail, (cmd, proc.returncode, out, errors)
        return out, errors

    def build(src, name, target="native", extra=()):
        path = root / (name + EXT)
        _, stats = run(CLI, "build", src, "--target", target, "-o", path, *extra)
        data = path.read_bytes()
        system = platform.system()
        if system == "Windows":
            assert data[:2] == b"MZ"
            offset = int.from_bytes(data[60:64], "little")
            assert data[offset:offset+4] == b"PE\0\0"
        elif system == "Darwin":
            assert data[:4] == b"\xcf\xfa\xed\xfe"
        elif system == "Linux":
            assert data[:4] == b"\x7fELF"
        return path, stats

    for name, expected in [("data.kg", 4), ("collections.kg", 3), ("vertice", 10)]:
        # 1.4 can emit collections directly. Exercise both dispatch paths
        # and read collector counters only from the explicit C11 backend.
        native, _ = run(CLI, "test", EXAMPLES / name, "--target", "native")
        out, stats = run(CLI, "test", EXAMPLES / name, "--target", "host")
        assert native == out, (native, out)
        assert out.endswith(f"{expected} passed\n") and "live=0 " in stats, (out, stats)

    out, stats = run(CLI, "test", ROOT / "tests/host_collections.kg", "--target", "host")
    assert out.endswith("7 passed\n") and "live=0 " in stats, (out, stats)
    mixed_collections(run)
    # A one-item join may still point at a caller's value. Unused fields keep effects.
    (root / "ownership.kg").write_text("""
import std::text
struct Pair { left:String, right:String }
fn side(n:Int) -> String uses Console { print(n) return str(n) }
fn trimmed(s:String) -> String {
    let joined=text::join([s], ",")
    return trim(joined)
}
fn display(s:String) -> String {
    let row=text::join(["  ",s,"  "], "")
    return trim(row)
}
fn main() uses Console {
    let original=input()
    assert_eq(trimmed(original),"hi")
    assert_eq(display(original),"hi")
    assert_eq(original," hi ")
    assert_eq(display(""),"")
    assert_eq(Pair(right:side(1),left:side(2)).right,"1")
    let retained=input()
    for i in 0..400 {
        assert_eq(len(input()),512)
    }
    assert_eq(input(),"")
    print(retained)
}
""", encoding="utf-8")
    app, _ = build("ownership.kg", "ownership", "host")
    # Reusing the spill buffer must not overwrite an earlier input. Split a
    # scalar across chunks and alternate LF, CRLF and a final empty line.
    retained = "a"*255 + "🚗" + "b"*256
    lines = ("x"*512 + "\n" + "y"*512 + "\r\n")*200
    out, stats = run(app, stdin=" hi \n" + retained + "\r\n" + lines + "\r\n")
    assert out == "1\n2\n" + retained + "\n", out
    pauses = re.search(r"total_us=(\d+) max_us=(\d+) allocations=(\d+) scratch_hits=(\d+)", stats)
    assert pauses, stats
    total, longest, allocations, hits = map(int, pauses.groups())
    assert total >= longest and allocations > 0 and hits >= 399, stats
    assert "live=0 " in stats and "cached=0" in stats, stats
    for case, expected in [("list", "737130486"), ("map", "81995244"), ("inspect", "368503818")]:
        source = ROOT / "benchmarks/host" / f"{case}.kg"
        out, stats = run(CLI, "run", source, "--target", "host")
        assert out.strip() == expected and "live=0 " in stats, (out, stats)
        # Copying on every update used to trigger thousands of collections.
        # Leave headroom for object layout differences. Never gate on timing.
        assert int(re.search(r"collections=(\d+)", stats)[1]) < 50, stats

    for case, expected in [("strings", "6799862"), ("gc", "62040586285")]:
        source = ROOT / "benchmarks/host" / f"{case}.kg"
        out, stats = run(CLI, "run", source, "--target", "host")
        assert out.strip() == expected and "live=0 " in stats, (out, stats)
        peak = int(re.search(r" peak=(\d+)", stats)[1])
        reuse = re.search(r"reused=(\d+) reserved_peak=(\d+) cached=(\d+)", stats)
        assert reuse, stats
        hits, reserved, cached = map(int, reuse.groups())
        assert hits > 0 and peak <= reserved <= peak + 128 * 1024 and cached == 0, stats
        print(f"{case} verified. {stats.strip()}")

    # Exercise relinking with live and dead objects interleaved in the heap.
    # Packets nest reusable small objects and arrays too large for the cache.
    # The oldest retained objects must survive repeated sweeps and reuse.
    (root / "relink.kg").write_text("""
struct Packet {
    payload: Array<Int, 64>,
    label: String
}
fn packet(i:Int) -> Packet {
    return Packet(payload: [i; 64], label: str(i))
}
fn main() {
    var retained: List<Packet> = []
    for i in 0..2000 {
        let temporary = packet(i + 10000)
        if i % 47 == 0 {
            retained = push(retained, packet(i))
        }
        assert_eq(temporary.payload[63], Some(i + 10000))
        assert_eq(temporary.label, str(i + 10000))
    }
    assert_eq(len(retained), 43)
    for i in 0..43 {
        let p = retained[i].unwrap_or(packet(-1))
        assert_eq(p.payload[0], Some(i * 47))
        assert_eq(p.payload[63], Some(i * 47))
        assert_eq(p.label, str(i * 47))
    }
}
""", encoding="utf-8")
    app, _ = build("relink.kg", "relink", "host")
    out, stats = run(app)
    assert not out and "live=0 " in stats and " cached=0" in stats, (out, stats)
    assert int(re.search(r"collections=(\d+)", stats)[1]) > 10, stats
    assert int(re.search(r"reused=(\d+)", stats)[1]) > 0, stats

    mixed = ROOT / "benchmarks/host/utf8.kg"
    out, _ = run(CLI, "test", mixed, "--target", "host")
    assert out.endswith("1 passed\n"), out
    app, _ = build(mixed, "utf8", "host")
    out, stats = run(app)
    assert out == "1275000\n" and "live=0 " in stats, (out, stats)

    # The emitter selects math independently of text. No string expression
    # in either program can implicitly pull in formatting or math headers.
    (root / "float.kg").write_text(
        'import std::math fn main() uses Console { print(math::sqrt(36.0).unwrap_or(0.0)) }')
    out, stats = run(CLI, "run", "float.kg", "--target", "host")
    assert out == "6\n" and "live=0 " in stats, (out, stats)
    (root / "keys.kg").write_text(
        'fn main() { var xs = {true: 7} xs = put(xs, false, 3) xs = put(xs, true, 9) '
        'assert_eq(keys(xs), [false, true]) assert_eq(xs[true], Some(9)) '
        'xs = remove(xs, false) assert_eq(len(xs), 1) }')
    run(CLI, "run", "keys.kg", "--target", "host")

    # Only stable keys can be reused. Calls in the fallback and delta
    # still execute left to right even when the key already exists.
    (root / "order.kg").write_text("""
fn trace(n:Int)->Int uses Console {print(n) return n}
fn main() uses Console {
    var xs={1:7, 2:9}
    xs=put(xs, 1, xs[1].unwrap_or(trace(5))+trace(6))
    xs=put(xs, trace(1), xs[trace(2)].unwrap_or(trace(8))+trace(4))
    print(xs[1].unwrap_or(0))
}""")
    out, _ = run(CLI, "run", "order.kg", "--target", "host")
    assert out == "5\n6\n1\n2\n8\n4\n13\n", out
    (root / "scalars.kg").write_text(SCALARS, encoding="utf-8")
    scalars, _ = build("scalars.kg", "scalars", "host")
    out, stats = run(scalars, stdin=b"a\x00b\n")
    assert out == "-9223372036854775808\ntrue\nfalse\n-0.25\n2.5\n42\n0\ntrue\n", out
    assert "live=0 " in stats, stats

    # The first field spans two input chunks inside a four-byte scalar.
    # Preserve embedded NULs, a CRLF boundary, and a final line without LF.
    (root / "text.kg").write_text(TEXT, encoding="utf-8")
    text, _ = build("text.kg", "text", "host")
    row = "x" * 255 + "🚗,a\0b"
    long_line = "à" * 32768
    payload = f"retained 🚗\r\n-9223372036854775808\n{row}\r\n{long_line}\r\nlast"
    out, stats = run(text, stdin=payload)
    assert out == ("list\nindex\nfallback\nnumber\nnumber\nindex\nfallback\nfallback\nretained 🚗\n"
                   + row.replace(",", "|") + "\n" + long_line + "\nlast\n"), out
    assert "live=0 " in stats
    for invalid in (b"\xc0\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"x" * 255 + b"\xf0\x9f"):
        _, error = run(text, stdin=invalid + b"\n", fail=True)
        assert "invalid UTF-8 input" in error, error

    # A literal and a consumed integer result need no per-iteration objects.
    (root / "static.kg").write_text(
        'fn main() { for i in 0..10000 { assert_eq(parse_int("12").unwrap_or(0),12) } }')
    constant, _ = build("static.kg", "constant", "host")
    _, stats = run(constant)
    assert "live=0 peak=0 collections=1" in stats, stats

    (root / "heap.kg").write_text(HEAP, encoding="utf-8")
    cache = ["--incremental", "cache"]
    app, stats = build("heap.kg", "first", "host", cache)
    assert "0 reused, 1 compiled" in stats, stats
    again, stats = build("heap.kg", "again", "host", cache)
    assert "1 reused, 0 compiled" in stats and app.read_bytes() == again.read_bytes()
    out, stats = run(again)
    assert out == "1\n2\ndone\n", out
    live, peak, cycles = map(int, re.search(r"live=(\d+) peak=(\d+) collections=(\d+)", stats).groups())
    assert live == 0 and peak < 1024 * 1024 and cycles > 10, stats
    print(f"{platform.system()} {platform.machine()} verified. {stats.strip()}")

    (root / "heap.kg").write_text("fn main() uses Console { print(42) }")
    changed, stats = build("heap.kg", "changed", "host", cache)
    assert "0 reused, 1 compiled" in stats
    out, heap = run(changed)
    assert out == "42\n" and "live=0 peak=0 collections=1" in heap, (out, heap)
    run(CLI, "build", "heap.kg", "--target", "host", "-o", app, fail=True)
    assert app.read_bytes() == again.read_bytes()
    for expr in ["9223372036854775807+1", "-9223372036854775808 % -1", "3/0"]:
        (root / "trap.kg").write_text(f"fn main() {{ let x = {expr} }}")
        _, errors = run(CLI, "run", "trap.kg", "--target", "host", fail=True)
        assert "integer overflow or division by zero" in errors, errors
    (root / "trap.kg").write_text(
        'fn main() { var x = 9223372036854775807 if true { x = x + 1 } else { x = x - 1 } }')
    _, errors = run(CLI, "run", "trap.kg", "--target", "host", fail=True)
    assert "integer overflow or division by zero" in errors, errors
    for args in [["--record","x.ktr","--record","y.ktr"], ["--allow-net", "http://localhost"]]:
        run(CLI, "run", "heap.kg", "--target", "native", *args, fail=True)
    _, errors = run(CLI, "build", EXAMPLES / "tasks.kg", "--target", "native", fail=True)
    assert "E101" in errors, errors

    data = root / "meus perfis"
    data.mkdir()
    grants = ["--allow-read", data, "--allow-write", data]
    (root / "files.kg").write_text(FILES, encoding="utf-8")
    (root / "outside").write_text("original")
    (data / "bad.txt").write_bytes(b"\xff")
    (data / "big.txt").write_bytes(b"a" * 1048577)
    (data / "a").mkdir()
    if os.name != "nt":
        (data / "link").symlink_to(root / "outside")
    else:
        (data / "link").mkdir()
    run(CLI, "run", "files.kg", "--target", "native", *grants)
    assert (root / "outside").read_text() == "original"
    assert (data / "a/é.txt").read_bytes() == "olá".encode()
    assert not (data / "escape").exists()

    play, _ = build(CUP, "vertice")
    recover, _ = build(CUP / "recover.kg", "recover")
    assert "FileRead denied" in run(play)[0]
    season = (CUP / "season.txt").read_text(encoding="utf-8").splitlines()
    legacy = "BEGIN VERTICE 1\n" + "\n".join(season[:2]) + "\nEND VERTICE 1\n"
    (data / "profile.v1").write_bytes(legacy.encode())
    profile = data / "profile.json"
    assert "FileWrite denied" in run(play, "--allow-read", data, stdin="save\nend\n")[0]
    assert not profile.exists()
    out, _ = run(play, *grants, stdin="save\nend\n")
    assert "Saldo final | 5000 créditos" in out
    old = profile.read_bytes()
    out, _ = run(play, *grants, stdin="\n".join(season[1:]) + "\n")
    assert out.count("Prêmio |") == 2 and "1º | me | Você | 68 pts" in out, out
    assert "Campeão | Você" in out and "Saldo final | 13350 créditos" in out
    assert json.loads(profile.read_bytes()) == {
        "format": "vertice", "version": 2, "credits": 13350, "journal": season[:4]
    }
    assert (data / "profile.backup.json").read_bytes() == old
    assert "0 bytes gravados" in run(play, *grants, stdin="save\nend\n")[0]
    profile.write_bytes(b"corrupt")
    assert "Perfil não carregado" in run(play, *grants)[0]
    assert "Perfil recuperado" in run(recover, *grants)[0]
    assert (data / "profile.before-restore.json").read_bytes() == b"corrupt"
    assert profile.read_bytes() == old and (data / "profile.v1").read_bytes() == legacy.encode()
    assert "Falha ao recuperar" in run(recover, *grants)[0]
    print("Vértice verified: migration, grants, payouts, persistence, backup and recovery")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
