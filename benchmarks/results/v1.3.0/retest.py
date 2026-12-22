"""Check the HTTP follow-up archive and reproduce the comparison tables."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
from statistics import median
import sys
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from collect import FOLLOW_UP
import persistent
from regressions import compare

ARCHIVE = "b3eb798fb21b60b50f2afc7235d099e7d320affc974a96bdbd811cde9a1cc326"
RUN_URL = "https://github.com/Personed/Krygo/actions/runs/"
SYSTEMS = {"linux": "Linux", "windows": "Windows", "macos": "Darwin"}
PREVIOUS = "1052bb9"


def read_reports():
    path = HERE / "http.zip"
    if sha256(path.read_bytes()).hexdigest() != ARCHIVE:
        raise ValueError("Unexpected HTTP archive")
    with ZipFile(path) as z:
        sources = json.loads(z.read("manifest.json"))
        if sorted(z.namelist()) != sorted(["manifest.json", *sources]):
            raise ValueError("Unexpected report set")
        for key, info in sources.items():
            raw = z.read(key)
            commit, filename = key.split("/")
            if sha256(raw).hexdigest() != info["sha256"] or not info["revision"].startswith(commit):
                raise ValueError(f"Bad source for {key}")
            if info["revision"] == FOLLOW_UP.head and info["member"] == "scale.json":
                platform = filename.removesuffix(".json")
                with ZipFile(FOLLOW_UP.folder / (platform + ".zip")) as full:
                    if info["run"] != FOLLOW_UP.run or raw != full.read("scale.json"):
                        raise ValueError("HTTP data differs from the full comparison")
            yield commit, filename, info, json.loads(raw)


def burst(data, case):
    kind = case.split("-")[0]
    rows = [r for r in data["rows"] if r["workload"] == case]
    if (data["http"]["after_env"] != persistent.CONFIG or
            data["http"]["turns"][kind] != (persistent.TURNS if kind == "persistent" else 1) or
            sorted(r["metric"] for r in rows) != ["ns_per_request", "p95_session_ns"]):
        raise ValueError(f"Inconsistent workload for {case}")
    repeated = any(row["warning"] for row in rows)
    for row in rows:
        series = [(4, row)]
        if repeated:
            series.append((12, row["confirmation"]))
        elif "confirmation" in row:
            raise ValueError("Unexpected confirmation")
        for count, sample in series:
            a, b = sample["before"], sample["after"]
            warning = compare(case + " " + row["metric"], a, b)
            if (len(a) != count or sample["metric"] != row["metric"] or
                    sample["workload"] != case or warning != sample["warning"]):
                raise ValueError("Invalid series or warning")
    return {row["metric"]: row for row in rows}


def cell(row):
    a, b = median(row["before"]), median(row["after"])
    return f"{a/1e6:.3f} → {b/1e6:.3f} ({b/a-1:+.1%})"


def delta(row):
    text = f"{row['delta_pct']:+.1f}%"
    return f"**{text}**" if row["warning"] else text


def report():
    original = {}
    for system in SYSTEMS:
        with ZipFile(HERE / (system + ".zip")) as z:
            original[system] = json.loads(z.read("scale.json"))["compilers"]
    regular, focused = {}, []
    for commit, name, info, data in read_reports():
        link = RUN_URL + str(info["run"]) + "/artifacts/" + str(info["artifact"])
        if name.startswith("persistent-"):
            if (data["system"], data["machine"], data["rounds"]) != ("Windows", "AMD64", 36):
                raise ValueError("Unexpected Windows runner or rounds")
            if data["summary"] != list(persistent.summarize(data)):
                raise ValueError("Invalid balanced comparison")
            focused.append((commit, link, data))
        else:
            system = name.removesuffix(".json")
            if data["system"] != SYSTEMS[system] or data["compilers"]["before"] != original[system]["before"]:
                raise ValueError("Wrong release or platform")
            if commit == PREVIOUS and data["compilers"] != original[system]:
                raise ValueError("Initial PR differs from archived benchmark")
            regular[commit, system] = (link, data)
    commits = [PREVIOUS, *dict.fromkeys(c for c, _, _ in focused)]
    if FOLLOW_UP.head[:7] not in commits or set(regular) != {(c, system) for c in commits for system in SYSTEMS}:
        raise ValueError("Each revision needs an independent scale comparison on every platform")
    latest = [d for c, _, d in focused if c == FOLLOW_UP.head[:7]]
    if len(latest) != 2:
        raise ValueError("The revised scheduler requires two complete balanced runs")
    changes = []
    faster = 0
    for data in latest:
        series = {label: [row["p95_session_ns"] for row in data["rows"]
                          if row["label"] == label and row["clients"] == 8]
                  for label in ("stable", "candidate")}
        a, b = series["stable"], series["candidate"]
        changes.append(f"{median(b)/median(a)-1:+.1%}")
        faster += sum(y < x for x, y in zip(a, b))
    lines = ["# Windows HTTP retest", "",
             "The [original comparison](README.md) flagged session p95 with eight persistent clients. "
             "The [full follow-up](follow-up/README.md) measures the revised compiler on all three platforms. "
             "Lower times are better. Each persistent session includes connection setup and three validated replies.", "",
             "## Changes and results", "",
             f"With eight clients the revised scheduler had a lower p95 in {faster} of 72 pairs against 1.2.0. "
             f"The median changes were {changes[0]} and {changes[1]}. Both runs used hosts with a 1.2.0 "
             "median above 3 ms. The result may differ on faster hosts. Compare versions within each "
             "run because the baseline varies between machines.", "",
             "The first change (`795dcfe`) returned newly accepted plaintext sockets to the bounded queue "
             "when the request had not arrived. One of the two Windows runners still showed a slowdown at "
             "eight clients (+36.4% despite 4.5% less time per request).", "",
             "The next revision (`cc324ff`) limited speculative accepts to one wave of workers. It gave a "
             "lone recent writer up to 100 µs to send another request. A new connection can briefly rejoin "
             "the queue for up to 2 ms without resetting its read deadline. This trades bounded polling "
             "for fewer switches between connections. The default serial listener remains unchanged.", "",
             "A warning requires a median slowdown of at least 10% with at least 75% of pairs slower. "
             "Bold deltas in the balanced tables mark these warnings. The percentage in the last column "
             "compares total burst time divided by request count with the same measurement on 1.2.0.", "",
             "## Balanced Windows runs", "",
             "Each runner compiled v1.2.0, the previous PR head (`1052bb9`) and the indicated candidate. "
             "Both 1.3 servers used four I/O workers and 1,024 queue slots. Version 1.2 used its serial "
             "listener. The client started a fresh server outside the clock for every measurement. "
             "After six warmup rounds, each of the six launch orders ran six times at every client count. "
             "The tables show medians of per-burst p95 values. With eight clients p95 is the slowest session.", ""]
    for number, (commit, link, data) in enumerate(focused, 1):
        expected = dict(stable=original["windows"]["before"], previous=original["windows"]["after"],
                        candidate=regular[commit, "windows"][1]["compilers"]["after"])
        if data["compilers"] != expected:
            raise ValueError("The regular and focused comparisons used different compiler binaries")
        lines.extend([f"### [Run {number} · {commit}]({link})", "",
                      "| Clients | 1.2.0 (ms) | Previous (ms) | Candidate (ms) | vs 1.2.0 | vs previous | Slower than 1.2.0 | Time/request |",
                      "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"])
        index = {(r["clients"], r["metric"], r["reference"]): r for r in data["summary"]}
        for n in persistent.LEVELS:
            a, b = (index[n, "p95_session_ns", ref] for ref in ("stable", "previous"))
            lines.append(f"| {n} | {a['before_ns']/1e6:.3f} | {b['before_ns']/1e6:.3f} | "
                         f"{a['after_ns']/1e6:.3f} | {delta(a)} | {delta(b)} | "
                         f"{a['slower']}/36 | {delta(index[n, 'ns_per_request', 'stable'])} |")
        lines.append("")
    lines.extend(["## Standard scale suite", "",
                  "This separate job compares the PR with v1.2.0. The table reports the initial four pairs "
                  "in milliseconds. A median slowdown of at least 10% with at least 75% of pairs slower on "
                  "either timed metric triggers 12 more pairs. The final column shows those p95 retests.", "",
                  "| Revision and runner | Clients | Initial p95 | Retest p95 |",
                  "| --- | ---: | ---: | ---: |"])
    for commit in commits:
        for system in SYSTEMS:
            url, data = regular[commit, system]
            title = "macOS" if system == "macos" else data["system"]
            for n in (1, 8, 32, 128, 512):
                row = burst(data, f"persistent-{n}")["p95_session_ns"]
                extra = cell(row["confirmation"]) if "confirmation" in row else "—"
                lines.append(f"| [{commit} · {title}]({url}) | {n} | {cell(row)} | {extra} |")
    lines.extend(["", "## Windows streaming control", "",
                  "These 32 clients each read one response with 16 chunks. The table includes both timed "
                  "metrics in milliseconds and all available retests.", "",
                  "| Revision | Metric | Initial | Retest |", "| --- | --- | ---: | ---: |"])
    for commit in commits:
        url, data = regular[commit, "windows"]
        for metric, row in burst(data, "streams-32").items():
            extra = cell(row["confirmation"]) if "confirmation" in row else "—"
            label = "p95" if metric == "p95_session_ns" else "Time/request"
            lines.append(f"| [{commit}]({url}) | {label} | {cell(row)} | {extra} |")
    lines.extend(["", "## Reproduction", "",
                  "Run `python -X utf8 benchmarks/results/v1.3.0/retest.py` to verify [the raw reports](http.zip) "
                  "and rebuild these tables in memory. The ZIP preserves selected GitHub artifact members with "
                  "their original line endings and includes a manifest with commit IDs and SHA-256 digests. "
                  "The archive keeps both attempts even where Actions replaced an older artifact.", "",
                  "To measure new builds, follow the [scale setup](../../scale.md) and run "
                  "`python -X utf8 benchmarks/persistent.py STABLE PREVIOUS CANDIDATE persistent.json` "
                  "with the three release-mode compiler paths in that order."])
    return "\n".join(lines) + "\n"


def verify(write=False):
    out = HERE / "http.md"
    content = report().encode()
    if write:
        out.write_bytes(content)
    if out.read_bytes() != content:
        raise SystemExit("Stale HTTP report")
    print("Verified persistent HTTP comparisons")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    verify(parser.parse_args().write)
