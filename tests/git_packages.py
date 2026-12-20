"""Exercise the CLI against a real Git remote, entirely on loopback."""
import functools
import http.server
import json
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

    (library / "krygo.toml").write_text('[package]\nname = "points"\nversion = "1.4.0"\nentry = "lib.kg"\n')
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
            pending = json.loads(run(app, CLI, "outdated", "--json"))
            assert len(pending) == 1 and pending[0]["locked"] == first and pending[0]["available"] == new
            index = root / "index"
            index.mkdir()
            publish = [CLI, "publish", "--registry", index, "--description", "Scoreboard",
                       "--git", url, "--subdir", "points"]
            assert new in run(library, *publish, "--dry-run")
            assert not (index / "krygo-index").exists()
            run(library, *publish)
            run(library, *publish)
            assert (index / "krygo-index").read_text() == f"krygo-index 1\npoints\tgit+{url}#{new}:points\tScoreboard\n"
            run(library, *publish, "--rev", "v1.0.0", error="remote file differs")
            assert lock.read_bytes() == saved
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



def transitive(root):
    repo = root / "repo"
    repo.mkdir()
    app = root / "app"
    run(root, CLI, "new", "app")
    run(repo, "git", "init", "-b", "main")
    handler = functools.partial(Handler, directory=str(root))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as httpd:
        threading.Thread(target=httpd.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{httpd.server_port}/graph.git"
        prefix = f"git+{url}#main:"

        def package(name, body, **deps):
            folder = repo / name
            folder.mkdir(exist_ok=True)
            (folder / "lib.kg").write_text(body)
            metadata = f'[package]\nname = "{name}"\nversion = "1.0.0"\n[dependencies]\n'
            metadata += "".join(f'{key} = "{src}"\n' for key, src in deps.items())
            (folder / "krygo.toml").write_text(metadata)

        def push():
            run(repo, "git", "add", ".")
            run(repo, "git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                "commit", "-m", "Dependency graph")
            run(repo, "git", "update-server-info")
            shutil.copytree(repo / ".git", root / "graph.git", dirs_exist_ok=True,
                            copy_function=shutil.copyfile)

        def add(name, error=None):
            run(app, CLI, "add", name, "--git", url, "--rev", "main", "--subdir", name, error=error)

        manifest = app / "krygo.toml"
        lock = app / "krygo.lock"
        try:
            package("points", "pub fn score()->Int{return 21}")
            for name in ["race", "cup"]:
                package(name, "import points pub fn total()->Int{return points::score()}",
                        points=prefix + "points")
            package("season", "import race import cup pub fn result()->Int{return race::total()+cup::total()}",
                    race=prefix + "race", cup=prefix + "cup")
            package("circular", "", loop=prefix + "loop")
            package("loop", "", circular=prefix + "circular")
            package("alternate", "pub fn score()->Int{return 9}")
            package("conflict", "", points=prefix + "alternate")
            package("foreign", "", ext="git+https://example.invalid/lib.git#main")
            package("local", "", local_lib="files")
            push()
            (app / "main.kg").write_text("import season fn main() uses Console{ print(season::result()) }")
            add("season")
            assert run(app, CLI, "run") == "42"
            assert "season -> cup, race" in run(app, CLI, "info")
            assert [x.split("\t")[0] for x in lock.read_text().splitlines()[1:]] == [
                "cup", "points", "race", "season"]
            saved = manifest.read_bytes(), lock.read_bytes()
            for name, error in [("circular", "cyclic dependency"), ("conflict", "conflicting sources"),
                                ("foreign", "undeclared Git origin"), ("local", "local dependency")]:
                add(name, error)
                assert saved == (manifest.read_bytes(), lock.read_bytes())
            package("points", "pub fn score()->Int{return 34}")
            push()
            shutil.rmtree(app / ".krygo")
            run(app, CLI, "fetch", "--locked")
            assert lock.read_bytes() == saved[1] and run(app, CLI, "run") == "42"
            rows = lock.read_text().splitlines()
            lock.write_text("\n".join(row for row in rows if not row.startswith("points\t")) + "\n")
            run(app, CLI, "check", error="not pinned")
            run(app, CLI, "fetch", "--locked", error="missing or stale")
            lock.write_bytes(saved[1])
            run(app, CLI, "update", "points")
            assert run(app, CLI, "run") == "68"
            add("race")
            run(app, CLI, "remove", "season")
            assert len(lock.read_text().splitlines()) == 3
        finally:
            httpd.shutdown()
    (app / "main.kg").write_text("import race fn main() uses Console{ print(race::total()) }")
    assert run(app, CLI, "run") == "34"
    cached = app / ".krygo" / lock.read_text().splitlines()[1].split("\t")[3]
    (cached / "krygo.toml").write_text("modified")
    run(app, CLI, "check", error="modified package cache")
    run(app, CLI, "remove", "race")
    assert lock.read_text().splitlines() == ["krygo-lock 1"]
    print("Transitive packages: diamond, conflict, cycle, origin, restore, selective update, pruning")


def registry(root):
    """Narrow a direct range through two levels of transitive dependencies."""
    repo, app = root / "catalog", root / "app"
    repo.mkdir()
    run(repo, "git", "init", "-b", "main")
    run(root, CLI, "new", "app")
    manifest, lock = app / "krygo.toml", app / "krygo.lock"
    handler = functools.partial(Handler, directory=str(root))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as httpd:
        threading.Thread(target=httpd.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{httpd.server_port}/catalog.git"
        flags = ["--registry", url, "--rev", "main"]

        def publish(tag=None):
            run(repo, "git", "add", ".")
            run(repo, "git", "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                "commit", "-m", tag or "Registry")
            if tag:
                run(repo, "git", "tag", tag)
            run(repo, "git", "update-server-info")
            shutil.copytree(repo / ".git", root / "catalog.git", dirs_exist_ok=True,
                            copy_function=shutil.copyfile)
            return run(repo, "git", "rev-parse", "HEAD")

        try:
            points = repo / "points"
            points.mkdir()
            versions = {}
            for tag, result in [("v1.2.0", 20), ("v1.2.7", 27), ("v1.7.0", 70), ("v2.0.0", 99)]:
                (points / "lib.kg").write_text(f"pub fn score()->Int{{return {result}}}")
                versions[tag] = publish(tag)
            index = repo / "krygo-index"
            rows = f"krygo-index 1\npoints\tgit+{url}#^1.0.0:points\tRace results\n"
            for name, deps in [("cup", {"points": "~1.2.0"}), ("race", {"points": "^1.2.4"}),
                               ("season", {"race": "main", "cup": "main"}), ("clash", {"points": "^2.0.0"})]:
                folder = repo / name
                folder.mkdir()
                (folder / "lib.kg").write_text("pub fn total()->Int{return 1}")
                metadata = f'[package]\nname = "{name}"\nversion = "1.0.0"\n[dependencies]\n'
                metadata += "".join(f'{key} = "git+{url}#{rev}:{key}"\n' for key, rev in deps.items())
                (folder / "krygo.toml").write_text(metadata)
                rows += f"{name}\tgit+{url}#main:{name}\tLeague\n"
            index.write_text(rows)
            publish()
            assert run(root, CLI, "search", "RESULTS", *flags).startswith("points\t")
            assert len(run(root, CLI, "search", *flags).splitlines()) == 5
            run(app, CLI, "add", "absent", *flags, error="absent from the registry")
            run(app, CLI, "add", "points", *flags, "--version", "^^1.0.0", error="stable tag")
            run(app, CLI, "add", "points", *flags, "--version", "v1.2.0")
            assert versions["v1.2.0"] in lock.read_text()
            run(app, CLI, "remove", "points")
            (app / "main.kg").write_text("import points fn main() uses Console{ print(points::score()) }")
            run(app, CLI, "add", "points", *flags, "--version", "^1.1.0")
            assert run(app, CLI, "run") == "70"
            run(app, CLI, "add", "season", *flags)
            assert run(app, CLI, "run") == "27"
            graph = json.loads(run(app, CLI, "tree", "--json"))
            assert graph["dependencies"] == ["points", "season"]
            libs = {p["name"]: p for p in graph["packages"]}
            assert libs["points"]["commit"] == versions["v1.2.7"]
            assert libs["points"]["source"] == f"git+{url}#~1.2.4:points"
            assert libs["season"]["dependencies"] == ["cup", "race"]
            assert f"@ {versions['v1.2.7']}" in run(app, CLI, "tree")
            saved = manifest.read_bytes(), lock.read_bytes()
            run(app, CLI, "add", "clash", *flags, error="conflicting sources")
            index.write_text(rows.replace(url, "https://elsewhere.invalid/a.git", 1))
            publish()
            run(app, CLI, "search", *flags, error="invalid registry entry")
            assert saved == (manifest.read_bytes(), lock.read_bytes())
            shutil.rmtree(app / ".krygo")
            run(app, CLI, "fetch", "--locked")
            assert saved[1] == lock.read_bytes()
            run(app, CLI, "update", "points")
            assert run(app, CLI, "run") == "27"
        finally:
            httpd.shutdown()
    run(app, CLI, "remove", "season")
    assert "#^1.1.0:points" in lock.read_text() and run(app, CLI, "run") == "27"
    print("Registry: discovery, version selection, intersection, conflict rollback, graph, offline restore")


if __name__ == "__main__":
    for case in [exercise, transitive, registry]:
        with tempfile.TemporaryDirectory() as tmp:
            case(Path(tmp))
