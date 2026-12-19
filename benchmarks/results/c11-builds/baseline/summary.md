# Krygo compiler comparisons

Linux x86-64 6.18.64 · AMD EPYC 9V45 96-Core Processor · 1 available CPUs

Started 2026-12-19T15:49:18+00:00 · revision `06abc23bee7246250a62ecd55526cf986c429828`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 2.177 | 17.100 | 1.085 | — | 939 |
| race | Krygo host | 85.161 | 13.901 | 0.244 | 512 | 17104 |
| race | Krygo wasm | 2.265 | 79.387 | 3.678 | 41060 | 454 |
| race | Krygo rust | 735.804 | 15.547 | 1.728 | 944 | 375136 |
| race | Rust | 53.843 | 9.062 | 0.887 | 944 | 337832 |
| race | C++ | 45.069 | 10.654 | 0.330 | 512 | 14472 |
| race | Go | 82.673 | 12.200 | 0.736 | 1780 | 1507488 |
| race | Kotlin/JVM | 6370.391 | 65.524 | 7.988 | 32844 | 5943280 |
| race | Python | — | 145.795 | 4.182 | 5888 | — |
| fib | Krygo native | 1.150 | 7.547 | 0.245 | — | 653 |
| fib | Krygo host | 90.133 | 6.154 | 0.314 | 512 | 17272 |
| fib | Krygo wasm | 1.059 | 61.450 | 6.422 | 41060 | 267 |
| fib | Krygo rust | 629.488 | 6.736 | 0.714 | 928 | 375120 |
| fib | Rust | 42.007 | 3.733 | 0.208 | 944 | 337736 |
| fib | C++ | 54.444 | 2.106 | 0.114 | 512 | 14472 |
| fib | Go | 91.584 | 7.383 | 0.487 | 1780 | 1507488 |
| fib | Kotlin/JVM | 5825.211 | 50.338 | 5.418 | 32588 | 5943126 |
| fib | Python | — | 112.492 | 4.700 | 5888 | — |
| primes | Krygo native | 1.598 | 64.618 | 0.432 | — | 980 |
| primes | Krygo host | 82.634 | 61.786 | 1.414 | 512 | 17136 |
| primes | Krygo wasm | 2.036 | 188.504 | 6.517 | 41060 | 453 |
| primes | Krygo rust | 712.512 | 53.602 | 0.349 | 1024 | 375120 |
| primes | Rust | 50.117 | 55.017 | 1.504 | 1056 | 337920 |
| primes | C++ | 55.498 | 60.619 | 0.485 | 512 | 14472 |
| primes | Go | 85.739 | 63.866 | 1.414 | 1780 | 1507488 |
| primes | Kotlin/JVM | 6268.725 | 108.371 | 3.713 | 32716 | 5943259 |
| primes | Python | — | 1213.705 | 61.935 | 5888 | — |
| laps | Krygo native | 175.543 | 16.999 | 0.640 | 640 | 22376 |
| laps | Krygo rust | 813.215 | 13.364 | 0.293 | 1048 | 385824 |
| laps | Rust | 99.807 | 3.337 | 0.083 | 1072 | 346928 |
| laps | C++ | 235.999 | 5.058 | 0.365 | 1536 | 14696 |
| laps | Go | 83.438 | 4.738 | 0.333 | 1864 | 1527968 |
| laps | Kotlin/JVM | 7108.311 | 181.485 | 24.827 | 53836 | 5943830 |
| laps | Python | — | 29.697 | 1.928 | 6016 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.1
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Debian 14.2.0-19) 14.2.0
- C++ — g++ (Debian 14.2.0-19) 14.2.0
- Python — Python 3.12.16
- Node.js — v24.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-1-deb13u1-Debian)
- JVM — openjdk version "21.0.13.1" 2026-11-17
