# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V45 96-Core Processor · 4 available CPUs

Started 2026-12-19T19:20:20+00:00 · revision `e61e9c669a50d9d9d1543ef153bd9f42d36b63e2`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.124 | 15.288 | 0.157 | 388 | 939 |
| race | Krygo host | 45.220 | 10.281 | 0.179 | 1544 | 14464 |
| race | Krygo wasm | 1.063 | 48.139 | 2.008 | 48576 | 454 |
| race | Krygo rust | 463.824 | 13.177 | 0.277 | 2196 | 375128 |
| race | Rust | 60.736 | 7.811 | 0.074 | 2128 | 337824 |
| race | C++ | 54.198 | 9.506 | 0.198 | 1544 | 14464 |
| race | Go | 75.164 | 10.937 | 0.178 | 1916 | 1507488 |
| race | Kotlin/JVM | 3398.459 | 58.424 | 0.743 | 42364 | 5879956 |
| race | Python | — | 141.274 | 4.939 | 9448 | — |
| fib | Krygo native | 0.986 | 7.090 | 0.049 | 388 | 653 |
| fib | Krygo host | 41.318 | 5.109 | 0.055 | 1544 | 14464 |
| fib | Krygo wasm | 1.118 | 32.478 | 1.450 | 48128 | 267 |
| fib | Krygo rust | 475.311 | 5.947 | 0.306 | 2132 | 375096 |
| fib | Rust | 53.349 | 3.506 | 0.060 | 2168 | 337728 |
| fib | C++ | 64.333 | 1.778 | 0.054 | 1544 | 14464 |
| fib | Go | 77.548 | 6.106 | 0.082 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3221.129 | 46.953 | 1.108 | 42048 | 5879802 |
| fib | Python | — | 93.785 | 1.597 | 9408 | — |
| primes | Krygo native | 1.071 | 61.576 | 1.170 | 388 | 980 |
| primes | Krygo host | 48.717 | 48.826 | 0.374 | 1544 | 14464 |
| primes | Krygo wasm | 1.240 | 150.316 | 2.331 | 50012 | 453 |
| primes | Krygo rust | 486.798 | 50.544 | 0.709 | 2136 | 375112 |
| primes | Rust | 58.730 | 50.955 | 0.707 | 2168 | 337896 |
| primes | C++ | 56.625 | 58.323 | 0.670 | 1544 | 14464 |
| primes | Go | 74.868 | 58.757 | 1.621 | 1916 | 1507488 |
| primes | Kotlin/JVM | 3475.058 | 103.719 | 1.436 | 42140 | 5879935 |
| primes | Python | — | 1160.361 | 14.041 | 9444 | — |
| laps | Krygo native | 123.560 | 8.372 | 0.084 | 1848 | 18816 |
| laps | Krygo rust | 536.738 | 12.486 | 0.077 | 2208 | 385816 |
| laps | Rust | 100.473 | 3.270 | 0.018 | 2244 | 346904 |
| laps | C++ | 213.223 | 4.576 | 0.026 | 3676 | 14560 |
| laps | Go | 85.136 | 4.349 | 0.105 | 1872 | 1527968 |
| laps | Kotlin/JVM | 3470.742 | 93.571 | 0.587 | 59416 | 5880506 |
| laps | Python | — | 34.035 | 0.447 | 9732 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.1
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- C++ — g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- Python — Python 3.12.16
- Node.js — v22.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-LTS)
- JVM — openjdk version "21.0.13.1" 2026-11-17 LTS
