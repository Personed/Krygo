# Krygo compiler comparisons

Linux x86-64 6.18.64 · AMD EPYC 9V45 96-Core Processor · 9 available CPUs

Started 2026-12-19T15:25:48+00:00 · revision `c5d65c8307ccf4c243693cb9fb8ece4d34494895`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 0.916 | 15.471 | 0.304 | — | 939 |
| race | Krygo host | 70.424 | 13.497 | 0.373 | 512 | 17104 |
| race | Krygo wasm | 0.922 | 70.253 | 5.794 | 40264 | 454 |
| race | Krygo rust | 487.445 | 13.627 | 0.130 | 1036 | 375136 |
| race | Rust | 40.499 | 8.316 | 0.358 | 944 | 337832 |
| race | C++ | 41.111 | 10.493 | 0.429 | 512 | 14472 |
| race | Go | 62.606 | 12.109 | 1.151 | 1908 | 1507488 |
| race | Kotlin/JVM | 3340.690 | 47.224 | 1.537 | 34484 | 5943280 |
| race | Python | — | 141.735 | 7.735 | 5888 | — |
| fib | Krygo native | 0.958 | 7.473 | 0.170 | — | 653 |
| fib | Krygo host | 90.867 | 6.276 | 0.436 | 512 | 17272 |
| fib | Krygo wasm | 1.238 | 50.184 | 2.202 | 40136 | 267 |
| fib | Krygo rust | 541.817 | 5.836 | 0.179 | 956 | 375120 |
| fib | Rust | 41.460 | 3.649 | 0.241 | 1056 | 337736 |
| fib | C++ | 54.823 | 2.072 | 0.169 | 512 | 14472 |
| fib | Go | 67.874 | 6.124 | 0.245 | 1908 | 1507488 |
| fib | Kotlin/JVM | 3072.353 | 44.906 | 2.671 | 33976 | 5943126 |
| fib | Python | — | 111.533 | 3.819 | 5888 | — |
| primes | Krygo native | 0.951 | 65.317 | 1.360 | — | 980 |
| primes | Krygo host | 79.003 | 62.145 | 0.578 | 512 | 17136 |
| primes | Krygo wasm | 0.952 | 197.803 | 9.730 | 40392 | 453 |
| primes | Krygo rust | 494.611 | 54.406 | 1.876 | 944 | 375120 |
| primes | Rust | 43.725 | 56.377 | 2.782 | 1024 | 337920 |
| primes | C++ | 45.164 | 61.585 | 1.042 | 512 | 14472 |
| primes | Go | 68.530 | 64.202 | 2.365 | 1908 | 1507488 |
| primes | Kotlin/JVM | 3271.882 | 103.138 | 6.889 | 34612 | 5943259 |
| primes | Python | — | 1144.945 | 21.065 | 5888 | — |
| laps | Krygo native | 205.487 | 16.543 | 0.439 | 640 | 22376 |
| laps | Krygo rust | 595.913 | 13.250 | 0.374 | 1040 | 385824 |
| laps | Rust | 140.873 | 3.469 | 0.265 | 1076 | 346912 |
| laps | C++ | 282.074 | 4.737 | 0.105 | 1536 | 14696 |
| laps | Go | 88.312 | 3.841 | 0.189 | 1992 | 1527968 |
| laps | Kotlin/JVM | 3385.037 | 80.470 | 3.345 | 55480 | 5943830 |
| laps | Python | — | 26.797 | 0.679 | 6016 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.0
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Debian 14.2.0-19) 14.2.0
- C++ — g++ (Debian 14.2.0-19) 14.2.0
- Python — Python 3.12.16
- Node.js — v24.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-1-deb13u1-Debian)
- JVM — openjdk version "21.0.13.1" 2026-11-17
