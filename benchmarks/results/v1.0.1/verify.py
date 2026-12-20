"""Check the archived PR #12 comparisons and recalculate the release tables."""
import json
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host
import compare_tools

BASE = "44c13d90e93b9c3d855f66aafb59937e410596dd"
MERGE = "11e11e805f39724e0538b0bcccc3b994a9201dc7"
SYSTEMS = {"linux": "Linux", "windows": "Windows", "macos": "Darwin"}


def samples(folder, suite, count=20):
    path = folder / suite
    data = json.loads((path / "samples.json").read_bytes())
    assert data["environment"]["system"] == SYSTEMS[folder.name]
    assert (data["baseline"], data["environment"]["revision"]) == (BASE, MERGE)
    assert (data["samples"], data["build_samples"]) == (count, 6)
    target = suite if suite in {"host", "native", "tools"} else "rust"
    assert data["target"] == target
    table = compare_tools.table if suite == "tools" else compare_host.table
    assert table(data) == (path / "summary.md").read_text(encoding="utf-8")
    rows = {r["workload"]: r for r in data["rows"]}
    assert len(rows) == len(data["rows"])
    for row in rows.values():
        for key in ("before", "after"):
            item = row[key]
            if suite == "tools":
                assert len(item) == count and min(item) > 0
            else:
                assert len(item["run_ns"]) == count and min(item["run_ns"]) > 0
                assert len(item["build_ns"]) == 6 and min(item["build_ns"]) > 0
    return rows


def change(row, metric=None):
    a, b = (median(row[k][metric] if metric else row[k]) for k in ("before", "after"))
    return b / a - 1


def verify():
    readme = (HERE / "README.md").read_text(encoding="utf-8")
    for platform, system in SYSTEMS.items():
        root = HERE / platform
        builds = json.loads((root / "rebuild.json").read_bytes())
        assert builds["system"] == system
        for key, sha in [("before", BASE), ("after", MERGE)]:
            side = builds[key]
            assert side["revision"] == sha
            assert len(side["sizes"]) == len(side["build_ns"]) == 4
            assert min(side["sizes"]) > 0 and min(side["build_ns"]) > 0
        rust = samples(root, "rust")
        assert set(rust) == set(samples(root, "host")) == set(compare_host.WORKLOADS)
        assert set(samples(root, "native")) == set(compare_host.NATIVE_CASES)
        assert set(samples(root, "vertice")) == {"vertice"}
        tools = samples(root, "tools")
        assert tuple(tools) == compare_tools.EDIT_CASES
        if platform == "linux":
            assert set(samples(root, "repeat", 60)) == {"fib", "map"}
        metrics = [change(builds, "sizes"), change(builds, "build_ns"), change(tools["check"])]
        metrics += [median(change(r, k) for r in rust.values()) for k in ("build_ns", "run_ns")]
        label = "macOS" if system == "Darwin" else system
        row = f"| {label} | " + " | ".join(f"{n:+.1%}" for n in metrics) + " |"
        assert row in readme, row
        print(row)
        for suite, count in [("original", 120), ("large", 40)]:
            data = samples(root, suite, count)
            size = 4096 if suite == "original" else 2097152
            assert {k: r["expected"] for k, r in data.items()} == compare_host.list_answers(size)
            values = [change(data[k], "run_ns") for k in ("inspect", "list")]
            row = f"| {label} | [{size:,}]({platform}/{suite}/summary.md) | {count} | "
            row += " | ".join(f"{v:+.2%}" for v in values) + " |"
            assert row in readme, row
            print(row)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Verification requires assertions")
    verify()
