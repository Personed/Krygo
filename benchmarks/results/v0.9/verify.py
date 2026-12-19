"""Verify the 0.9 package, editor and backend archive and reproduce its comparison tables."""
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host
import compare_tools
import run

BASE = "4a6b4d0f2bb4c41f1680c5fdcb4f34ebc81f4b73"
INITIAL = "2431e67637dbda441871bdc6407976b414a823af"
SOURCE = "d699df078a04db04ab10f07ccf97f5611608ead5"
MERGE = "f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07"
SYSTEMS = {
    "windows": ("Windows", "Windows x86-64"),
    "macos": ("Darwin", "macOS ARM64"),
    "linux": ("Linux", "Linux x86-64"),
    "local": ("Linux", "Local Linux"),
    "original": ("Linux", "Local Linux vs #6"),
}


def read(folder, revision, system, render):
    data = json.loads((folder / "samples.json").read_text(encoding="utf-8"))
    env = data["environment"]
    assert (env["revision"], env["system"]) == (revision, system), folder
    assert env["laps_sha256"] == hashlib.sha256(run.lap_data()).hexdigest()
    assert render(data) == (folder / "summary.md").read_text(encoding="utf-8"), folder
    return data


def samples(row, builds, runs, linux):
    assert (len(row["build_ns"]), len(row["run_ns"])) == (builds, runs)
    assert all(type(v) is int and v > 0 for v in row["build_ns"] + row["run_ns"])
    assert len(row["peak_kib"]) == (runs if linux else 0)
    assert all(type(v) is int and v >= 0 for v in row["peak_kib"])
    if builds:
        assert row["bytes"] > 0


def paired(folder, system, target):
    path = HERE / folder
    if target == "native":
        path /= "native"
    local = folder in ("local", "original")
    data = read(path, SOURCE if local else MERGE, system, compare_host.table)
    assert (data["baseline"], data["target"]) == (INITIAL if folder == "original" else BASE, target)
    assert data["linux_stats"] == (system == "Linux" and target == "host")
    builds, runs = (10, 40) if folder == "local" else (6, 20)
    assert (data["build_samples"], data["samples"]) == (builds, runs)
    expected = compare_host.NATIVE_CASES if target == "native" else compare_host.WORKLOADS
    assert [(r["workload"], r["expected"]) for r in data["rows"]] == list(expected.items())
    for row in data["rows"]:
        if folder != "original":
            assert row["before"]["bytes"] == row["after"]["bytes"]
        if data["linux_stats"]:
            for key in ("calls", "requested_bytes", "peak_bytes", "reserved_peak", "collections", "reused"):
                assert row["before"][key] == row["after"][key]
        for item in (row["before"], row["after"]):
            samples(item, builds, runs, system == "Linux")
            if data["linux_stats"]:
                assert item["cached"] == item["live_bytes"] == 0
                assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
    return data


def suite():
    data = read(HERE / "ci-suite", MERGE, "Linux", run.table)
    assert "Krygo — krygo 0.9.0" in data["versions"]
    names = {(case, "Krygo " + t) for case in run.CASES for t in run.targets(case)}
    names.update((case, lang) for case in run.CASES
                 for lang in ("C++", "Go", "Python", "Rust", "Kotlin/JVM"))
    assert len(data["rows"]) == len(names) == 34 and data["samples"] == 9
    assert {(r["workload"], r["name"]) for r in data["rows"]} == names
    for row in data["rows"]:
        assert row["expected"] == run.CASES[row["workload"]]
        samples(row, 0 if row["name"] == "Python" else 3, 9, True)


def ratio(row, key):
    def value(label):
        x = row[label][key]
        return x if key == "bytes" else median(x)
    return value("after") / value("before")


def tooling(folder, host, digest):
    env = host["environment"]
    data = read(HERE / folder / "tools", env["revision"], env["system"], compare_tools.table)
    for key in ("environment", "baseline", "samples", "compiler_bytes"):
        assert data[key] == host[key], folder
    assert (data["packages"], data["helpers_per_package"]) == (24, 96)
    assert data["fixture_sha256"] == digest and data["target"] == "tools"
    assert tuple(r["workload"] for r in data["rows"]) == compare_tools.CASES
    for row in data["rows"]:
        labels = ["after", "before"] if row["workload"] in compare_tools.PAIRED else ["after"]
        assert set(row) == {"workload", *labels}
        for label in labels:
            assert len(row[label]) == data["samples"]
            assert all(type(n) is int and n > 0 for n in row[label])
    return {r["workload"]: r for r in data["rows"]}


def tables():
    checks = ["| Runner | Full check | Unchanged | After edit |",
              "| --- | ---: | ---: | ---: |"]
    commands = ["| Runner | Package info | Symbols | Tree | Compiler size |",
                "| --- | ---: | ---: | ---: | ---: |"]
    backends = ["| Runner | Target | Build time | File size | Process time |",
                "| --- | --- | ---: | ---: | ---: |"]
    with TemporaryDirectory() as tmp:
        digest = compare_tools.fixture(Path(tmp) / "project")
    for folder, (system, label) in SYSTEMS.items():
        host = paired(folder, system, "host")
        native = paired(folder, system, "native")
        assert native["environment"] == host["environment"]
        tools = tooling(folder, host, digest)
        link = f"[{label}]({folder}/tools/summary.md)"

        def change(name):
            a, b = (median(tools[name][k]) / 1e6 for k in ("before", "after"))
            return f"{a:.3f} → {b:.3f} ({b/a-1:+.1%})"

        checks.append(f"| {link} | " + " | ".join(change(case) for case in
                                                   ("check", "unchanged", "edited")) + " |")
        size = host["compiler_bytes"]
        commands.append(f"| {link} | {change('info')} | {median(tools['symbols']['after'])/1e6:.3f} | "
                        f"{median(tools['tree']['after'])/1e6:.3f} | "
                        f"{size['before']:,} → {size['after']:,} ({size['after']/size['before']-1:+.1%}) |")
        for target, data, directory in [("C11", host, folder), ("Native", native, folder + "/native")]:
            changes = [geometric_mean(ratio(r, key) for r in data["rows"]) - 1
                       for key in ("build_ns", "bytes", "run_ns")]
            backends.append(f"| {label} | [{target}]({directory}/summary.md) | " +
                            " | ".join("0.0%" if abs(x) < 0.0005 else f"{x:+.1%}" for x in changes) + " |")
    return tuple("\n".join(rows) for rows in (checks, commands, backends))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O to enable verification")
    suite()
    overview = (HERE / "README.md").read_text(encoding="utf-8")
    for table in tables():
        assert table in overview
        print(table, end="\n\n")
    print("Verified 15 paired reports and 34 Linux language configurations.")
