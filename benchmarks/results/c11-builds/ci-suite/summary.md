# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T16:10:36+00:00 · revision `98cbcf0b381c1b987707ce3cfffd5feca663cec8`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.265 | 17.169 | 0.237 | 388 | 939 |
| race | Krygo host | 77.707 | 11.732 | 0.081 | 1544 | 14464 |
| race | Krygo wasm | 1.215 | 56.573 | 1.356 | 48536 | 454 |
| race | Krygo rust | 590.940 | 14.935 | 0.234 | 2128 | 375128 |
| race | Rust | 66.198 | 10.843 | 0.101 | 2220 | 337824 |
| race | C++ | 61.878 | 11.684 | 0.122 | 1544 | 14464 |
| race | Go | 94.897 | 12.838 | 0.178 | 1788 | 1507488 |
| race | Kotlin/JVM | 4256.442 | 67.327 | 2.518 | 42296 | 5879956 |
| race | Python | — | 271.410 | 13.174 | 9408 | — |
| fib | Krygo native | 1.171 | 11.156 | 0.140 | 388 | 653 |
| fib | Krygo host | 67.966 | 7.498 | 0.126 | 1544 | 14464 |
| fib | Krygo wasm | 1.205 | 42.497 | 1.205 | 48164 | 267 |
| fib | Krygo rust | 568.347 | 8.552 | 0.379 | 2140 | 375096 |
| fib | Rust | 60.959 | 4.951 | 0.072 | 2164 | 337728 |
| fib | C++ | 79.593 | 2.666 | 0.041 | 1544 | 14464 |
| fib | Go | 91.026 | 8.546 | 0.149 | 1916 | 1507488 |
| fib | Kotlin/JVM | 4065.847 | 57.563 | 3.792 | 42136 | 5879802 |
| fib | Python | — | 148.920 | 4.114 | 9420 | — |
| primes | Krygo native | 1.231 | 79.479 | 1.285 | 388 | 980 |
| primes | Krygo host | 74.851 | 65.739 | 0.970 | 1544 | 14464 |
| primes | Krygo wasm | 1.126 | 213.991 | 6.756 | 49900 | 453 |
| primes | Krygo rust | 576.343 | 66.370 | 1.309 | 2140 | 375112 |
| primes | Rust | 70.947 | 65.951 | 0.637 | 2168 | 337896 |
| primes | C++ | 75.007 | 75.401 | 0.427 | 1544 | 14464 |
| primes | Go | 98.743 | 76.296 | 0.597 | 1916 | 1507488 |
| primes | Kotlin/JVM | 4285.886 | 130.080 | 1.580 | 42192 | 5879935 |
| primes | Python | — | 2220.818 | 24.939 | 9448 | — |
| laps | Krygo native | 168.133 | 19.899 | 0.191 | 1848 | 18816 |
| laps | Krygo rust | 676.845 | 17.709 | 0.149 | 2208 | 385816 |
| laps | Rust | 122.871 | 4.677 | 0.123 | 2236 | 346904 |
| laps | C++ | 280.448 | 6.275 | 0.090 | 3660 | 14560 |
| laps | Go | 94.351 | 5.938 | 0.139 | 1872 | 1527968 |
| laps | Kotlin/JVM | 4227.109 | 118.391 | 0.612 | 59832 | 5880506 |
| laps | Python | — | 46.408 | 0.436 | 9732 | — |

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
