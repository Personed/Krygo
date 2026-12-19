"""Stage and smoke-test the compiler that GitHub Actions will archive."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "target" / "distribution"


def output(*args, cwd=ROOT):
    return subprocess.check_output(args, text=True, cwd=cwd, timeout=90).strip()


def stage():
    DIST.mkdir(parents=True, exist_ok=True)
    name = "krygo.exe" if os.name == "nt" else "krygo"
    executable = DIST / name
    shutil.copy2(ROOT / "target" / "release" / name, executable)
    version = output(executable, "--version")
    commit = os.getenv("GITHUB_SHA") or output("git", "rev-parse", "HEAD")
    host = next(s.removeprefix("host: ") for s in output("rustc", "-vV").splitlines()
                if s.startswith("host: "))
    with tempfile.TemporaryDirectory() as temp:
        output(executable, "new", "demo", cwd=temp)
        result = output(executable, "run", "demo", cwd=temp)
        native = output(executable, "run", "demo", "--target", "native", cwd=temp)
        if native != result:
            raise ValueError(f"Unexpected native output from {name}: {native}")
        if result != "Hello, Krygo!":
            raise ValueError(f"Unexpected output from {name}: {result}")
    checksum = hashlib.sha256(executable.read_bytes()).hexdigest()
    (DIST / "SHA256SUMS").write_bytes(f"{checksum}  {name}\n".encode())
    (DIST / "INSTALL.txt").write_text(
        f"{version} for {host}\nhttps://github.com/Personed/Krygo/tree/{commit}\n\n"
        "Extract the archive. On Linux and macOS, run chmod +x krygo.\n"
        "Add the extracted directory to PATH and run krygo --version.\n"
        "Use krygo new demo, then krygo check demo to check your setup.\n\n"
        "The default backend needs stable Rust and a native linker.\n"
        "Use --target wasm for scalar programs (run and test require Node.js).\n"
        "Use --target native for scalar programs without another compiler or linker.\n"
        "For C11 install GCC or Clang (MinGW-w64 GCC on Windows). Set CC to override.\n"
        "Cross-build with --target elf (Linux x64), pe (Windows x64) or macho (macOS ARM64).\n"
        "Optional HTTPS builds require Cargo, Rust 1.85+ and a C toolchain.\n"
        "Remote packages require Git. Outbound HTTP uses curl.\n"
        f"Read the guide at https://github.com/Personed/Krygo/blob/{commit}/README.md\n",
        encoding="utf-8")
    print(f"Verified {version} on {host} ({checksum})")


if __name__ == "__main__":
    stage()
