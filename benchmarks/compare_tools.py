"""Time package inspection and front-end commands on a generated project."""
import hashlib
import json
from statistics import median
import subprocess
from time import perf_counter_ns

PACKAGES = 24
HELPERS = 96
CASES = ("info", "check", "unchanged", "edited", "symbols", "tree")
PAIRED = CASES[:4]


def fixture(root):
    root.mkdir()
    manifest = '[package]\nname = "league"\nversion = "1.0.0"\n[dependencies]\n'
    imports = []
    for i in range(PACKAGES):
        name = f"team{i}"
        folder = root / name
        folder.mkdir()
        manifest += f'{name} = "{name}"\n'
        imports.append(f"import {name}\n")
        (folder / "lib.kg").write_bytes(
            b"import rules\npub fn total(n: Int) -> Int { return rules::score0(n) }\n")
        functions = [f"pub fn score{j}(n: Int) -> Int {{ return n * {j+1} + {i} }}\n" for j in range(HELPERS)]
        (folder / "rules.kg").write_bytes("".join(functions).encode())
    (root / "krygo.toml").write_bytes(manifest.encode())
    body = " + ".join(f"team{i}::total({i})" for i in range(PACKAGES))
    (root / "main.kg").write_bytes(("".join(imports) + "fn main() uses Console { print(" + body + ") }\n").encode())
    digest = hashlib.sha256()
    for file in sorted(root.rglob("*")):
        if file.is_file():
            digest.update(file.relative_to(root).as_posix().encode() + b"\0" + file.read_bytes() + b"\0")
    return digest.hexdigest()


def measure(cli, root, cache, case):
    args = [cli, case if case in ("info", "tree", "symbols") else "check"]
    if case != "info":
        args.append("--json")
    if cache:
        args.extend(["--incremental", cache])
    start = perf_counter_ns()
    result = subprocess.run(args, cwd=root, capture_output=True, timeout=30, check=True)
    elapsed = perf_counter_ns() - start
    if elapsed <= 0:
        raise ValueError("Nonpositive front-end measurement")
    if case == "info":
        expected = {f"team{i} = team{i}" for i in range(PACKAGES)}
        if set(result.stdout.decode().splitlines()[2:]) != expected:
            raise ValueError("Incomplete package list")
    elif case == "symbols":
        symbols = json.loads(result.stdout)
        if len(symbols) != 1 + PACKAGES * (1 + HELPERS) or sum(s["public"] for s in symbols) != len(symbols)-1:
            raise ValueError("Incomplete symbol index")
    elif case == "tree":
        graph = json.loads(result.stdout)
        if graph["dependencies"] != sorted(f"team{i}" for i in range(PACKAGES)) or len(graph["packages"]) != PACKAGES:
            raise ValueError("Incomplete dependency graph")
    elif json.loads(result.stdout) != {"ok": True}:
        raise ValueError("Unexpected check output")
    if cache:
        action = b"reused" if case == "unchanged" else b"checked"
        if result.stderr.strip() != b"incremental check: " + action:
            raise ValueError(f"Expected {action} for {case}, got {result.stderr!r}")
    return elapsed


def compare(work, compilers, metadata):
    root, cache = work / "league", work / "check-cache"
    checksum = fixture(root)
    leaf = root / "team0" / "rules.kg"
    source = leaf.read_bytes()
    # An invalid transitive edit must never look like a warm success.
    measure(compilers["after"], root, cache, "check")
    leaf.write_bytes(source.replace(b"return n * 1 + 0", b"return true", 1))
    error = subprocess.run([compilers["after"], "check", "--json", "--incremental", cache],
                           cwd=root, timeout=30, capture_output=True)
    if error.returncode != 1 or json.loads(error.stdout)["ok"] or b"rules.kg" not in error.stdout:
        raise ValueError("Missed invalid transitive edit")
    leaf.write_bytes(source)
    rows = []
    for case in CASES:
        order = list(compilers) if case in PAIRED else ["after"]
        row = dict(workload=case, **{key: [] for key in order})
        for i in range(metadata["samples"] + 1):
            if case == "edited":
                leaf.write_bytes(source if i % 2 else source.replace(b" + 0 ", b" + 1 ", 1))
            for label in order:
                incremental = label == "after" and case in ("unchanged", "edited")
                elapsed = measure(compilers[label], root, cache if incremental else None, case)
                if i:
                    row[label].append(elapsed)
            order.reverse()
        rows.append(row)
    return dict(metadata, target="tools", packages=PACKAGES, helpers_per_package=HELPERS,
                fixture_sha256=checksum, rows=rows)


def table(data):
    env = data["environment"]
    lines = ["# Package and editor commands", "", f"Baseline `{data['baseline']}`",
             "", f"Candidate `{env['revision']}`", "",
             f"{env['cpu']} · {env['system']} {env['kernel']} · {env['utc']}", "",
             f"{data['packages']} local packages, {data['helpers_per_package']} helper functions per package. "
             f"Median of {data['samples']} fresh processes per command after one warm-up. "
             "Times include launch and output capture. The baseline always runs a full check. "
             "The candidate uses an incremental cache only in the unchanged and edited rows. "
             "Each edit changes one imported helper, alternating two valid versions. "
             "Symbols and tree are new commands.", "",
             "| Command | Base ms | Candidate ms | Time change |",
             "| --- | ---: | ---: | ---: |"]
    for row in data["rows"]:
        after = median(row["after"]) / 1e6
        if "before" in row:
            before = median(row["before"]) / 1e6
            cells = f"{before:.3f} | {after:.3f} | {after/before-1:+.1%}"
        else:
            cells = f"— | {after:.3f} | —"
        lines.append(f"| {row['workload']} | {cells} |")
    return "\n".join(lines) + "\n"
