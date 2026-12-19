"""Cross-check the direct encoders with Rust, Node and the system C compiler."""
import os
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "target/release" / ("krygo.exe" if os.name == "nt" else "krygo")
NATIVE = platform.system() == "Linux" and platform.machine() == "x86_64"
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


def exercise(root):
    def run(*args, direct=True):
        env = os.environ.copy()
        if direct:
            env["RUSTC"] = str(root / "no-backend-installed")
        p = subprocess.run(args, cwd=root, capture_output=True, env=env, timeout=90)
        assert p.returncode == 0, (args, p.stdout, p.stderr)
        return p.stdout.decode("utf-8").replace("\r\n", "\n")

    (root / "program.kg").write_text(PROGRAM, encoding="utf-8")
    reference = run(CLI, "run", "program.kg", direct=False)
    for target in (["native", "host", "wasm"] if NATIVE else ["native", "wasm"]):
        actual = run(CLI, "run", "program.kg", "--target", target)
        assert actual == reference, (actual, reference)
        assert "1 passed" in run(CLI, "test", "program.kg", "--target", target)
        assert "2 passed" in run(CLI, "test", ROOT / "examples/fibonacci.kg", "--target", target)
        assert run(CLI, "run", SAMPLES / "main.kg", "--target", target) == "Vértice · 68 points\n"
        print(f"{target} matched Rust for recursion, branches, short circuit, UTF-8 and integer limits")

    (root / "math.kg").write_text(ARITHMETIC)
    run(CLI, "build", "math.kg", "--target", "wasm")
    print(run("node", ROOT / "tests/wasm.mjs", "math.wasm").strip())
    run(CLI, "build", SAMPLES / "cup.kg", "--target", "wasm")
    assert run("node", SAMPLES / "host.mjs") == "68\n"
    if not NATIVE:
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
