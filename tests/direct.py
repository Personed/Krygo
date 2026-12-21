"""Cross-check the direct encoders with Rust, Node and the system C compiler."""
import hashlib
import os
import struct
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/release" / ("krygo.exe" if os.name == "nt" else "krygo")
LOCAL = {("Linux", "x86_64"): "elf", ("Windows", "amd64"): "pe",
         ("Darwin", "arm64"): "macho"}.get((platform.system(), platform.machine().lower()))
SAMPLES = ROOT / "examples/native"

PROGRAM = r'''
fn fib(n:Int)->Int {
    if n<2 {return n}
    return fib(n-1)+fib(n-2)
}
fn positive(n:Int)->Bool{return n>0 && n<=10}
fn six(a:Int,b:Int,c:Int,d:Int,e:Int,f:Int)->Int {
    return a-b+c-d+e-f
}
fn hot(a:Int,b:Int,c:Int,d:Int,e:Int,f:Int)->Int {
    var result=0
    for i in 0..5 {
        if i==4 {return result+a+b+c+d+e+f}
        result=result+six(f,e,d,c,b,a)+fib(i)
    }
    return -1
}
fn main() uses Console {
    print(hot(1,2,3,4,5,6))
    let label="Vértice 🏁"
    let n=fib(15)
    let enabled=positive(9)
    print("{label} {n} {enabled}")
    print(-9223372036854775808)
    print(9223372036854775807)
    print(six(10, 3, 5, 7, 40, 2))
    print(-15/4)
    print(-15%4)
    print(0)
    var end=6
    var count=0
    for i in 1..end {
        end=0
        count=count+i
    }
    let original=count
    while count>0 {count=count-1}
    assert_eq(original,15)
    assert_eq(count,0)
    assert(false && 1/0==0 || true)
    assert(true || 1/0==0)
    assert(!positive(0))
    assert(8!=9 && 10>=10)
    if n>0 {
        let n=3
        print(n)
    }
    print(n)
    print(match n<700 {true=>42, false=>0})
}
test "recursion" {assert_eq(fib(10),55)}
'''
ARITHMETIC = """
pub fn plus(a:Int,b:Int)->Int{return a+b}
pub fn minus(a:Int,b:Int)->Int{return a-b}
pub fn product(a:Int,b:Int)->Int{return a*b}
pub fn quotient(a:Int,b:Int)->Int{return a/b}
pub fn remainder(a:Int,b:Int)->Int{return a%b}
pub fn less(a:Int,b:Int)->Bool{return a<b}
pub fn negate(a:Bool)->Bool{return !a}
"""


TAIL = """
fn swap(n:Int,a:Int,b:Int)->Int {
    if n==0 {return a*10+b}
    return swap(n-1,b,a)
}
fn step(a:Int,b:Int)->Int{return a+b+a}
fn first(a:Int,b:Int)->Int{return a}
fn trace(a:Int)->Int uses Console {print(a) return a}
fn main() uses Console {
    print(swap(500001,3,8))
    var x=2
    for i in 0..3 {
        x=step(x,first(trace(i),trace(i+10)))
    }
    print(x)
}
"""


BRANCHES = """
fn identity(n:Int)->Int {return n}
fn div_pair(n:Int,d:Int) uses Console {print(n/d) print(n%d)}
fn probe(i:Int)->Bool uses Console {print(i) return i<3}
fn score(x:Int, initial:Int)->Int {
    var total=initial
    if x<0 { total=total-7 }
    else { if x<4096 { total=total+1 } else { total=total+2147483648 } }
    return total
}
fn choose(n:Int, x:Int)->Int {
    var y=x
    if n>0 { y=y+1 } else { if 10/(n-1)>1 { y=y-1 } else { y=y+2 } }
    if n>=0 { y=y+1 }
    return y
}
fn limits(n:Int)->Int {
    if n<=4095 {return n}
    return identity(n-4096)*3
}
fn main() uses Console {
    var i=0
    while i<4 && probe(i) && 24/(3-i)>0 { i=i+1 }
    print(i)
    while i<3 && probe(i) { i=i+1 }
    print(score(-1,-9223372036854775801))
    print(score(4095,9223372036854775806))
    print(score(4096,0))
    print(choose(1,4))
    print(choose(-1,4))
    print(limits(4095))
    print(limits(4097))
    var d=3
    for round in 0..4 {
        print(97%d)
        d=d+2
    }
    print(-9223372036854775808/d)
    print(6*identity(7))
    print(7-identity(3))
    print(identity(11)-identity(4))
    print(identity(3)<identity(7))
    print(identity(4)+identity(5))
    div_pair(4294967295,3)
    div_pair(4294967296,3)
    div_pair(4294967295,4294967296)
    div_pair(9223372036854775807,4294967295)
    div_pair(-9223372036854775808,7)
    div_pair(-22,-5)
    var remaining=2
    while remaining>0 && 10/remaining>1 {
        remaining=remaining-1
    }
    assert_eq(remaining,0)
    while remaining!=0 { assert(false) }
    print(4294967297%identity(4294967296))
}
"""


def verify_pe(data):
    assert data[:2] == b"MZ"
    offset, = struct.unpack_from("<I", data, 60)
    assert struct.unpack_from("<4sHH", data, offset) == (b"PE\0\0", 0x8664, 3)
    optional = offset + 24
    assert struct.unpack_from("<H", data, optional)[0] == 0x20B
    for index, name in enumerate((b".text", b".idata", b".reloc")):
        header = optional + 240 + index * 40
        assert data[header:header + 8].rstrip(b"\0") == name
        size, start = struct.unpack_from("<II", data, header + 16)
        flags, = struct.unpack_from("<I", data, header + 36)
        assert start % 512 == 0 and start + size <= len(data)
        assert flags & 0xA0000000 != 0xA0000000  # never writable and executable
    for symbol in (b"KERNEL32.dll", b"GetStdHandle", b"WriteFile", b"ExitProcess"):
        assert symbol + b"\0" in data


def verify_macho(data):
    magic, cpu, _, kind, count, size = struct.unpack_from("<6I", data)
    assert (magic, cpu, kind) == (0xFEEDFACF, 0x100000C, 2)
    pos = 32
    commands = {}
    for _ in range(count):
        cmd, length = struct.unpack_from("<II", data, pos)
        assert length >= 8 and length % 8 == 0
        commands[cmd] = pos
        pos += length
    assert pos == 32 + size and 0x80000028 in commands and 0xC in commands
    end, size = struct.unpack_from("<II", data, commands[0x1D] + 8)
    assert end % 16 == 0 and len(data) == end + size
    assert struct.unpack_from(">5I", data, end) == (0xFADE0CC0, size, 1, 0, 20)
    cd = end + 20
    magic, length, _, _, hashes, _, _, pages, limit = struct.unpack_from(">9I", data, cd)
    assert (magic, length, limit) == (0xFADE0C02, size - 20, end)
    assert pages == (end + 4095) // 4096
    expected = b"".join(hashlib.sha256(data[i:min(i + 4096, end)]).digest()
                        for i in range(0, end, 4096))
    assert data[cd + hashes:] == expected


def arithmetic_vectors():
    # Keep the operations inside a function so constant folding cannot
    # answer for the target's multiplication, comparison and division code.
    cases = [(i, j) for i in (-1073741823, -7, -1, 0, 1, 7, 1073741823)
             for j in (-1000000001, -3, -1, 1, 3, 1000000001)]
    cases.extend([(-(1 << 62), 2), ((1 << 62) - 1, -2)])
    source = """
fn probe(a:Int,b:Int) uses Console {
    print(a+b) print(a-b) print(a*b) print(a/b) print(a%b)
    print(a==b) print(a!=b) print(a<b) print(a<=b) print(a>b) print(a>=b)
}
fn main() uses Console {
"""
    expected = []
    for a, b in cases:
        source += f"probe({a},{b})\n"
        q = abs(a) // abs(b) * (-1 if (a < 0) != (b < 0) else 1)
        expected.extend([a+b, a-b, a*b, q, a-q*b, a == b, a != b, a < b,
                         a <= b, a > b, a >= b])
    return source + "}", [str(x).lower() for x in expected]


def exercise(root):
    def run(*args, direct=True):
        env = os.environ.copy()
        if direct:
            env["RUSTC"] = str(root / "no-backend-installed")
            if "--target" in args and args[args.index("--target") + 1] != "host" and "--link" not in args:
                env["CC"] = env["RUSTC"]
        p = subprocess.run(args, cwd=root, capture_output=True, env=env, timeout=90)
        assert p.returncode == 0, (args, p.stdout, p.stderr)
        return p.stdout.decode("utf-8").replace("\r\n", "\n")

    (root / "program.kg").write_text(PROGRAM, encoding="utf-8")
    reference = run(CLI, "run", "program.kg", direct=False)
    for target, filename, verify in [("pe", "program.exe", verify_pe),
                                     ("macho", "program.macho", verify_macho)]:
        run(CLI, "build", "program.kg", "--target", target)
        verify((root / filename).read_bytes())
        if target == "macho" and LOCAL == target:
            run("codesign", "--verify", "--strict", root / filename)
        if target != LOCAL:
            result = subprocess.run([CLI, "run", "program.kg", "--target", target],
                                    cwd=root, capture_output=True, timeout=30)
            assert result.returncode and b"requires" in result.stderr
    for target in (["native", LOCAL, "host", "wasm"] if LOCAL else ["host", "wasm"]):
        actual = run(CLI, "run", "program.kg", "--target", target)
        assert actual == reference, (actual, reference)
        assert "1 passed" in run(CLI, "test", "program.kg", "--target", target)
        assert "2 passed" in run(CLI, "test", ROOT / "examples/fibonacci.kg", "--target", target)
        assert run(CLI, "run", SAMPLES / "main.kg", "--target", target) == "Vértice · 68 points\n"
        print(f"{target} matched Rust for recursion, branches, short circuit, UTF-8 and integer limits")

    (root / "branches.kg").write_text(BRANCHES)
    branches = run(CLI, "run", "branches.kg", direct=False)
    assert branches.splitlines()[:5] == ["0", "1", "2", "3", "3"]
    arithmetic, expected = arithmetic_vectors()
    (root / "vectors.kg").write_text(arithmetic)
    (root / "tail.kg").write_text(TAIL)
    for target in ([LOCAL, "wasm"] if LOCAL else ["wasm"]):
        assert run(CLI, "run", "branches.kg", "--target", target) == branches, target
        actual = run(CLI, "run", "vectors.kg", "--target", target)
        assert actual.splitlines() == expected, target
        print(f"{target} matched {len(expected)} signed arithmetic and comparison results")
        assert run(CLI, "run", "tail.kg", "--target", target) == "83\n0\n10\n1\n11\n2\n12\n20\n"
    if LOCAL:
        # All measured programs must still compile with the C compiler disabled.
        for case in ("race", "fib", "primes", "calls"):
            src = ROOT / "benchmarks" / case / "main.kg"
            assert "1 passed" in run(CLI, "test", src, "--target", "native")
        # Cross 4 KiB stack pages, the 4096-slot addressing boundary and
        # multiple code pages. Exercise nonconstant, checked arithmetic.
        stmts = "x=x+n\n" * 4400
        (root / "large.kg").write_text("fn sum(n:Int)->Int {var x=0\n" + stmts
                                      + "let last=n+7 return x+last} fn main() uses Console {print(sum(3))}")
        assert run(CLI, "run", "large.kg", "--target", LOCAL) == "13210\n"
        label = "São Paulo · 鈴鹿 🏁" * 3000
        (root / "huge.kg").write_text('fn main() uses Console {print("' + label + '")}', encoding="utf-8")
        assert run(CLI, "run", "huge.kg", "--target", LOCAL) == label + "\n"

    (root / "math.kg").write_text(ARITHMETIC)
    run(CLI, "build", "math.kg", "--target", "wasm")
    print(run("node", ROOT / "tests/wasm.mjs", "math.wasm").strip())
    run(CLI, "build", SAMPLES / "cup.kg", "--target", "wasm")
    assert run("node", SAMPLES / "host.mjs") == "68\n"
    if LOCAL != "elf":
        return

    run(CLI, "build", SAMPLES / "cup.kg", "--target", "object", "--header", "cup.h")
    run("cc", "-Wall", "-Werror", "-I.", SAMPLES / "host.c", "cup.o", "-o", "host")
    assert run(root / "host") == "68\n"
    run("cc", "-c", SAMPLES / "award.c", "-o", "award.o")
    run("ar", "rcs", "award.a", "award.o")
    for lib in ["award.o", "award.a"]:
        actual = run(CLI, "run", SAMPLES / "foreign.kg", "--target", "native", "--link", lib)
        assert actual == "C awarded 6800 credits\n"
    print("C interoperability verified with a generated header, relocatable object and archive")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
    # Exercise new direct programs on the local kernel and WebAssembly,
    # then check the portable C11/Rust boundary with the same compiler.
    import portable
    portable.main()
