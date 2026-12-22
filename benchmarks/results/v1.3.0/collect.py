"""Package original, allowlisted reports from the PR 18 Actions run."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

HERE = Path(__file__).resolve().parent
PLATFORMS = {"linux": "Linux-X64", "macos": "macOS-ARM64", "windows": "Windows-X64"}
BASE = "323b0931ae3471d63bd474a03d38ae7375350856"
HEAD = "d75d3646a44b14d2272ba6a78ea28245de582a81"
MERGE = "41d0d817c4e4f029c617a6ac1c350e3550328956"
RUN = 50944983171


def entries(system):
    suffix = PLATFORMS[system]
    yield "build.json", "krygo-" + suffix, "build.json"
    yield "replica.json", "replica-" + suffix, "build.json"
    yield "rebuild.json", "krygo-lists-" + suffix, "rebuild.json"
    cases = ["api.json", "edits.json", "confirmation/api.json", "scale.json"]
    if system == "windows":
        cases.append("balanced/api.json")
        controls = ["phases", "phases-8"]
    elif system == "macos":
        controls = [f"control/{route}-{n}" for route in ("health", "profile") for n in (1, 8, 32, 128)]
    else:
        controls = []
    for control in controls:
        cases.extend(f"{control}/{name}.json" for name in ("before", "after", "control"))
    for case in cases:
        yield case, "scenarios-" + suffix, case
    for report in ("samples.json", "summary.md"):
        for suite in ("large", "original", "repeat"):
            yield f"{suite}/{report}", "krygo-lists-" + suffix, f"{suite}/{report}"
        if system == "linux":
            yield "fib-map/" + report, "krygo-regressions-linux-x64", "base/" + report
        for suite in ("host", "rust", "native", "tools", "vertice"):
            source = report if suite == "host" else f"{suite}/{report}"
            archive = "krygo-c11-" + suffix
            if system == "linux":
                archive = "krygo-benchmarks-linux-x64"
                source = "c11/" + source
            yield f"{suite}/{report}", archive, source


def package(folder, output=HERE):
    artifacts = {}
    for file in folder.glob("*.json"):
        info = json.loads(file.read_bytes())
        ref = info["workflow_run"]
        if (ref["id"] != RUN or ref["head_sha"] != HEAD or ref["head_branch"] != "feat/1.3.0"
                or ref["repository_id"] != 1502947778 or file.stem != str(info["id"])):
            raise ValueError(f"Unexpected source {file}")
        current = artifacts.get(info["name"])
        if not current or info["created_at"] > current["created_at"]:
            artifacts[info["name"]] = info

    manifest = dict(run=RUN, head=HEAD, baseline=BASE, merge=MERGE, archives={}, files={})
    bundles = {}
    for system in PLATFORMS:
        for name, archive, entry in entries(system):
            meta = artifacts[archive]
            path = folder / f"{meta['id']}.zip"
            if archive not in manifest["archives"]:
                digest = "sha256:" + sha256(path.read_bytes()).hexdigest()
                if digest != meta["digest"] or path.stat().st_size != meta["size_in_bytes"]:
                    raise ValueError(f"Damaged or stale archive {archive}")
                manifest["archives"][archive] = dict(id=meta["id"], digest=digest, size=meta["size_in_bytes"])
            with ZipFile(path) as z:
                raw = z.read(entry)
                if name == "build.json":
                    binary = z.read("krygo.exe" if system == "windows" else "krygo")
                    if sha256(binary).hexdigest() != json.loads(raw)["sha256"]:
                        raise ValueError(f"Compiler hash mismatch for {system}")
            if name in ("build.json", "replica.json") and json.loads(raw)["commit"] != MERGE:
                raise ValueError("Cannot combine different test revisions")
            bundles.setdefault(system, {})[name] = raw
            manifest["files"][f"{system}/{name}"] = dict(archive=archive, entry=entry,
                                                         sha256=sha256(raw).hexdigest())
    output.mkdir(parents=True, exist_ok=True)
    for system, selected in bundles.items():
        with ZipFile(output / (system + ".zip"), "w") as z:
            for name, raw in sorted(selected.items()):
                info = ZipInfo(name)
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                z.writestr(info, raw, compress_type=ZIP_DEFLATED, compresslevel=9)
    (output / "sources.json").write_text(json.dumps(manifest, sort_keys=True, indent=2)+"\n",
                                         encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path, help="API metadata and downloads named ID.json and ID.zip")
    package(parser.parse_args().folder)
