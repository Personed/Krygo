# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T18:56:00+00:00 · revision `0e0ede322733f19c3a9431a93b928c5a22b7782f`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.122 | 15.957 | 0.017 | 388 | 939 |
| race | Krygo host | 67.746 | 10.906 | 0.022 | 1544 | 14464 |
| race | Krygo wasm | 1.071 | 53.521 | 1.853 | 48592 | 454 |
| race | Krygo rust | 504.834 | 13.794 | 0.088 | 2196 | 375128 |
| race | Rust | 57.740 | 10.055 | 0.026 | 2128 | 337824 |
| race | C++ | 240.222 | 10.808 | 0.023 | 1544 | 14464 |
| race | Go | 83.407 | 11.926 | 0.040 | 1916 | 1507488 |
| race | Kotlin/JVM | 3767.073 | 62.776 | 1.761 | 42264 | 5879956 |
| race | Python | — | 256.486 | 2.620 | 9424 | — |
| fib | Krygo native | 1.066 | 10.098 | 0.020 | 388 | 653 |
| fib | Krygo host | 63.571 | 6.687 | 0.016 | 1544 | 14464 |
| fib | Krygo wasm | 1.042 | 38.313 | 0.787 | 48240 | 267 |
| fib | Krygo rust | 539.470 | 7.622 | 0.160 | 2072 | 375096 |
| fib | Rust | 55.262 | 4.463 | 0.085 | 2168 | 337728 |
| fib | C++ | 72.509 | 2.395 | 0.009 | 1544 | 14464 |
| fib | Go | 88.448 | 7.855 | 0.039 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3703.345 | 54.493 | 3.402 | 42248 | 5879802 |
| fib | Python | — | 133.815 | 1.187 | 9448 | — |
| primes | Krygo native | 1.097 | 70.429 | 0.044 | 388 | 980 |
| primes | Krygo host | 70.313 | 58.519 | 0.045 | 1544 | 14464 |
| primes | Krygo wasm | 1.073 | 184.460 | 2.638 | 49932 | 453 |
| primes | Krygo rust | 521.432 | 58.459 | 0.030 | 2104 | 375112 |
| primes | Rust | 62.546 | 58.434 | 0.060 | 2120 | 337896 |
| primes | C++ | 67.852 | 67.093 | 0.046 | 1544 | 14464 |
| primes | Go | 82.772 | 68.669 | 0.127 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3750.655 | 118.157 | 2.665 | 42300 | 5879935 |
| primes | Python | — | 1897.488 | 57.792 | 9412 | — |
| laps | Krygo native | 155.738 | 18.733 | 0.070 | 1848 | 18816 |
| laps | Krygo rust | 609.716 | 16.284 | 0.070 | 2208 | 385816 |
| laps | Rust | 109.428 | 4.290 | 0.026 | 2244 | 346904 |
| laps | C++ | 268.373 | 5.738 | 0.026 | 3552 | 14560 |
| laps | Go | 84.162 | 5.478 | 0.040 | 1872 | 1527968 |
| laps | Kotlin/JVM | 3959.293 | 110.161 | 1.521 | 59844 | 5880506 |
| laps | Python | — | 43.417 | 0.985 | 9736 | — |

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
