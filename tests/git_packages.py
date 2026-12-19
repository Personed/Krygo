"""Exercise the CLI against a real Git remote, entirely on loopback."""
import functools
import http.server
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading

CLI = Path(sys.argv[1] if len(sys.argv) > 1 else ("target/debug/krygo.exe" if os.name == "nt" else "target/debug/krygo")).resolve()


def run(root, *args, error=None):
    result = subprocess.run(args, cwd=root, text=True, capture_output=True,
                            timeout=45, env={**os.environ, "NO_PROXY": "127.0.0.1"})
    if error is not None:
        assert result.returncode and error in result.stderr, result
    else:
        assert result.returncode == 0, result
    return result.stdout.strip()


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def exercise(root):
    repo = root / "league"
    app = root / "app"
    repo.mkdir()
    run(repo, "git", "init", "-b", "main")
    library = repo / "points"
    library.mkdir()
    (library / "lib.kg").write_text("import rules pub fn score()->Int{return points()}")
    (library / "ignored.txt").write_text("Only Krygo modules belong in the cache")

    def release(version, points):
        (library / "rules.kg").write_text(f"pub fn points()->Int{{return {points}}}")
        run(repo, "git", "add", ".")
        run(repo, "git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
            "commit", "-m", version)
        run(repo, "git", "tag", version)
        run(repo, "git", "update-server-info")
        return run(repo, "git", "rev-parse", "HEAD")

    first = release("v1.0.0", 10)
    release("v2.0.0", 99)
    run(root, CLI, "new", "app")
    (app / "main.kg").write_text("import race fn main() uses Console{ print(race::score()) }")
    handler = functools.partial(Handler, directory=str(root))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as httpd:
        threading.Thread(target=httpd.serve_forever, daemon=True).start()
        try:
            url = f"http://127.0.0.1:{httpd.server_port}/remote.git"
            bare = root / "remote.git"
            shutil.copytree(repo / ".git", bare, copy_function=shutil.copyfile)
            add = [CLI, "add", "race", "--git", url, "--rev", "^1.0.0"]
            old = (app / "krygo.toml").read_bytes()
            run(app, *add, error="lib.kg")
            assert (app / "krygo.toml").read_bytes() == old and not (app / "krygo.lock").exists()
            run(app, *add, "--subdir", "points")
            lock = app / "krygo.lock"
            assert first in lock.read_text()
            assert run(app, CLI, "run") == "10"
            assert not list((app / ".krygo").rglob("*.txt"))
            new = release("v1.4.0", 25)
            shutil.copytree(repo / ".git", bare, dirs_exist_ok=True, copy_function=shutil.copyfile)
            saved = lock.read_bytes()
            shutil.rmtree(app / ".krygo")
            run(app, CLI, "fetch", "--locked")
            assert lock.read_bytes() == saved and run(app, CLI, "run") == "10"
            run(app, CLI, "update", "race")
            assert new in lock.read_text() and run(app, CLI, "run") == "25"
        finally:
            httpd.shutdown()

    # No remote remains. A pinned cache can still serve the whole build.
    run(app, CLI, "fetch", "--locked")
    assert run(app, CLI, "run") == "25"
    cached = app / ".krygo" / lock.read_text().splitlines()[1].split("\t")[3]
    (cached / "rules.kg").write_text("pub fn points()->Int{return 42}")
    run(app, CLI, "check", error="modified package cache")
    run(app, CLI, "remove", "race")
    assert new not in lock.read_text()
    assert "race =" not in (app / "krygo.toml").read_text()
    print("Git packages: failure rollback, range, locked restore, update, offline, integrity, remove")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        exercise(Path(tmp))
