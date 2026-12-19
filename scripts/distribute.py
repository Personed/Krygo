"""Stage and smoke-test the compiler that GitHub Actions will archive."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from release import archive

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
        for _ in range(2):
            check = output(executable, "check", "demo", "--json", "--incremental", "cache", cwd=temp)
            if json.loads(check) != {"ok": True}:
                raise ValueError(f"Unexpected check result from {name}")
        if not any(row["name"] == "main" for row in json.loads(output(executable, "symbols", "demo", "--json", cwd=temp))):
            raise ValueError("Missing entry in project index")
        if json.loads(output(executable, "tree", "demo", "--json", cwd=temp))["packages"]:
            raise ValueError("Unexpected dependencies in new project")
        result = output(executable, "run", "demo", cwd=temp)
        native = output(executable, "run", "demo", "--target", "native", cwd=temp)
        if native != result:
            raise ValueError(f"Unexpected native output from {name}: {native}")
        if result != "Hello, Krygo!":
            raise ValueError(f"Unexpected output from {name}: {result}")
        if (os.getenv("GITHUB_EVENT_NAME") == "push" and os.getenv("GITHUB_REPOSITORY") == "Personed/Krygo"
                and os.getenv("RUNNER_OS") == "Linux"):
            # The branch can be tested even before the index reaches main.
            project = Path(temp) / "demo"
            output(executable, "add", "scoring", "--rev", commit, cwd=project)
            (project / "main.kg").write_text("import scoring fn main() uses Console{print(scoring::score([1,2,1]))}")
            if output(executable, "run", cwd=project) != "68":
                raise ValueError("Invalid registry sample")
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
    with tempfile.TemporaryDirectory() as temp:
        first, second = Path(temp) / "a.zip", Path(temp) / "b.zip"
        install = Path(temp) / "INSTALL.txt"
        shutil.copyfile(DIST / install.name, install)
        archive(first, install, executable)
        os.utime(install, (1000000000, 1000000000))
        archive(second, executable, install)
        if first.read_bytes() != second.read_bytes():
            raise ValueError("Archive depends on input timestamps or order")
    print(f"Verified {version} on {host} ({checksum})")


if __name__ == "__main__":
    stage()
