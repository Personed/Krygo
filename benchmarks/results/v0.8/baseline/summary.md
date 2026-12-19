# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · Intel(R) Xeon(R) 6973P-C · 4 available CPUs

Started 2026-12-19T19:39:32+00:00 · revision `8242478fa9b6394a9df9ea594d12e352fb3185bf`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 0.821 | 19.990 | 0.077 | 388 | 939 |
| race | Krygo host | 38.782 | 11.713 | 0.077 | 1544 | 14464 |
| race | Krygo wasm | 0.758 | 52.659 | 0.876 | 49008 | 454 |
| race | Krygo rust | 487.562 | 15.305 | 0.136 | 2192 | 375128 |
| race | Rust | 44.347 | 9.746 | 0.029 | 2228 | 337824 |
| race | C++ | 40.526 | 11.408 | 0.075 | 1544 | 14464 |
| race | Go | 68.070 | 12.343 | 0.125 | 1788 | 1507488 |
| race | Kotlin/JVM | 3534.321 | 60.461 | 1.683 | 42196 | 5879956 |
| race | Python | — | 186.433 | 3.206 | 9436 | — |
| fib | Krygo native | 0.766 | 7.054 | 0.014 | 388 | 653 |
| fib | Krygo host | 36.491 | 5.242 | 0.014 | 1544 | 14464 |
| fib | Krygo wasm | 0.754 | 32.443 | 0.854 | 48108 | 267 |
| fib | Krygo rust | 496.908 | 6.256 | 0.213 | 2220 | 375096 |
| fib | Rust | 43.767 | 3.993 | 0.090 | 2236 | 337728 |
| fib | C++ | 65.383 | 2.078 | 0.030 | 1544 | 14464 |
| fib | Go | 72.671 | 6.518 | 0.159 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3437.948 | 49.115 | 3.344 | 42076 | 5879802 |
| fib | Python | — | 99.944 | 0.114 | 9456 | — |
| primes | Krygo native | 0.855 | 86.369 | 0.124 | 388 | 980 |
| primes | Krygo host | 40.866 | 53.224 | 0.054 | 1544 | 14464 |
| primes | Krygo wasm | 0.902 | 211.221 | 2.838 | 49956 | 453 |
| primes | Krygo rust | 496.133 | 53.072 | 0.164 | 2068 | 375112 |
| primes | Rust | 46.922 | 53.337 | 0.176 | 2168 | 337896 |
| primes | C++ | 48.552 | 85.829 | 0.072 | 1544 | 14464 |
| primes | Go | 69.630 | 86.731 | 0.257 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3574.725 | 134.086 | 1.041 | 42220 | 5879935 |
| primes | Python | — | 1343.857 | 3.865 | 9428 | — |
| laps | Krygo native | 130.011 | 9.850 | 0.060 | 1848 | 18816 |
| laps | Krygo rust | 570.490 | 13.768 | 0.040 | 2208 | 385816 |
| laps | Rust | 91.773 | 4.038 | 0.017 | 2260 | 346904 |
| laps | C++ | 216.404 | 4.676 | 0.034 | 3676 | 14560 |
| laps | Go | 67.257 | 4.301 | 0.055 | 1936 | 1527968 |
| laps | Kotlin/JVM | 3644.645 | 92.819 | 2.809 | 59564 | 5880506 |
| laps | Python | — | 34.418 | 0.324 | 9744 | — |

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
