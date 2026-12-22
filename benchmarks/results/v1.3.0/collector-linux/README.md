# C11 collector: isolated Linux retest

This is a **pre-integration, local diagnostic**, not the final release matrix.
The candidate uses only the collector change on top of the previous PR head;
it does not include the compiler build or Windows transport changes.

The smaller v1.3 heap threshold caused more sweeps of the rolling telemetry
window. Instead of raising the threshold and trading memory for speed, the
collector now leaves its loops optimized for speed, keeps the mark worklist
local, and relinks only surviving objects in their original order. The poll
still marks its collection branch as unlikely. The cache and threshold
policies are unchanged.

| Version | Median ms | MAD ms | Managed peak bytes | Reserved peak bytes | Collections |
| --- | ---: | ---: | ---: | ---: | ---: |
| v1.2.0 | 28.775 | 0.611 | 125,264 | 125,440 | 602 |
| Previous v1.3 head | 29.359 | 0.901 | 106,976 | 109,072 | 863 |
| Isolated collector change | 27.843 | 0.729 | 106,976 | 109,072 | 863 |

The candidate median is 3.24% below v1.2 and 5.16% below the previous v1.3
head. It was faster in 48/60 and 50/60 paired rounds, respectively.
All three versions returned 62040586285. In separate diagnostic runs
they finished with zero live and cached bytes. Timing was not performed
with the GC diagnostic environment variables set.

[samples.json](samples.json) contains all 180 nanosecond measurements and
the execution order for each round. Build the same
[telemetry source](../../../host/gc.kg) with each compiler using
`krygo build benchmarks/host/gc.kg --target host -o BINARY`. The baseline
was commit `323b0931ae3471d63bd474a03d38ae7375350856`, the previous
candidate `f286641de5e41001c50a1f0bfd600151b581431a`.
The new candidate differs from the previous candidate by the isolated
collector implementation (a subsequent comment-only edit had no effect).

Measurements used the repository's `benchmarks/measure.c` timing harness
on Linux 6.18.64 x86-64, AMD EPYC 9V74, GCC 14.2.0, Rust 1.100.0,
and Python 3. Each fresh process was pinned to CPU 7. One warmup per
version was discarded; all six execution orders were present exactly ten
times (shuffled with seed 18). Every process output was checked. The
environment was shared, so these are diagnostic measurements rather than
a dedicated-host performance guarantee.

The compiler source snapshots were built offline. The cached registry
required temporary changes only to the dev dependency tree (serde_json
1.0.154, serde 1.0.229, memchr 2.8.3); both versions used identical
production dependency versions. The repository lockfile was unchanged.
The generated native files had these SHA-256 hashes:

| Version | SHA-256 |
| --- | --- |
| v1.2.0 | `36d5bded808ecd4fbf962fbc3ac3da6cef474b18c5a42354f6f48200c27e06cc` |
| Previous v1.3 head | `1dc73cfd9844ef15aac41d903d5e52db3558f6f85c39c7e918da718ca21ff056` |
| Isolated collector change | `3fc65359018640e82c38c8b24e148a6da1d06cc266616d326a6cde39488e4ef2` |

Independent of timing, the candidate passed `tests/host.py` including
12,000 collection edits, the new mixed live/dead heap regression,
Vértice persistence, and address and undefined-behavior sanitizer runs.
LeakSanitizer could not attach under the local ptrace restriction and was
disabled only for that local sanitizer run; CI still tests leak detection.
`tests/host_text.py` matched Rust for 4,047 UTF-8 inputs (60,705 outputs)
and every isolated non-ASCII scalar's case mappings.
