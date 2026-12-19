# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T16:26:51+00:00 · revision `4ce61402621b2ede693afd14e3d234fe58dee455`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.062 | 15.931 | 0.028 | 388 | 939 |
| race | Krygo host | 65.764 | 10.875 | 0.025 | 1544 | 14464 |
| race | Krygo wasm | 1.092 | 52.716 | 1.310 | 48660 | 454 |
| race | Krygo rust | 520.167 | 13.567 | 0.052 | 2196 | 375128 |
| race | Rust | 56.825 | 10.020 | 0.018 | 2112 | 337824 |
| race | C++ | 55.155 | 10.793 | 0.032 | 1544 | 14464 |
| race | Go | 85.725 | 11.852 | 0.038 | 1788 | 1507488 |
| race | Kotlin/JVM | 3691.123 | 61.170 | 0.838 | 42236 | 5879956 |
| race | Python | — | 248.655 | 3.515 | 9448 | — |
| fib | Krygo native | 1.038 | 10.081 | 0.050 | 388 | 653 |
| fib | Krygo host | 61.773 | 6.720 | 0.015 | 1544 | 14464 |
| fib | Krygo wasm | 1.033 | 38.007 | 0.761 | 48136 | 267 |
| fib | Krygo rust | 496.230 | 7.632 | 0.313 | 2128 | 375096 |
| fib | Rust | 53.954 | 4.445 | 0.079 | 2144 | 337728 |
| fib | C++ | 70.175 | 2.400 | 0.022 | 1544 | 14464 |
| fib | Go | 82.716 | 7.895 | 0.305 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3680.334 | 55.095 | 5.113 | 42088 | 5879802 |
| fib | Python | — | 130.626 | 0.700 | 9436 | — |
| primes | Krygo native | 1.098 | 70.348 | 0.166 | 388 | 980 |
| primes | Krygo host | 69.708 | 58.483 | 0.025 | 1544 | 14464 |
| primes | Krygo wasm | 1.076 | 187.834 | 4.905 | 49908 | 453 |
| primes | Krygo rust | 509.297 | 58.404 | 0.030 | 2192 | 375112 |
| primes | Rust | 60.169 | 58.356 | 0.053 | 2112 | 337896 |
| primes | C++ | 65.242 | 67.036 | 0.072 | 1544 | 14464 |
| primes | Go | 82.020 | 68.674 | 0.066 | 1916 | 1507488 |
| primes | Kotlin/JVM | 3663.014 | 116.998 | 1.448 | 42268 | 5879935 |
| primes | Python | — | 1876.244 | 71.150 | 9412 | — |
| laps | Krygo native | 150.891 | 18.723 | 0.160 | 1848 | 18816 |
| laps | Krygo rust | 593.267 | 16.054 | 0.083 | 2208 | 385816 |
| laps | Rust | 108.735 | 4.348 | 0.028 | 2252 | 346904 |
| laps | C++ | 258.435 | 5.737 | 0.013 | 3680 | 14560 |
| laps | Go | 83.405 | 5.402 | 0.102 | 2000 | 1527968 |
| laps | Kotlin/JVM | 3847.579 | 107.794 | 2.988 | 59760 | 5880506 |
| laps | Python | — | 43.845 | 0.259 | 9732 | — |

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
