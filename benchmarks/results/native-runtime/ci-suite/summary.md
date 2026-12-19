# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · INTEL(R) XEON(R) PLATINUM 8573C · 4 available CPUs

Started 2026-12-19T20:25:37+00:00 · revision `72f3e04bcc88b18b88f43674223510601f3945ef`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.039 | 17.125 | 0.008 | 388 | 726 |
| race | Krygo host | 56.383 | 15.729 | 0.039 | 1544 | 14464 |
| race | Krygo wasm | 0.986 | 54.751 | 1.438 | 48296 | 402 |
| race | Krygo rust | 676.319 | 20.823 | 0.150 | 2132 | 375128 |
| race | Rust | 61.056 | 13.101 | 0.032 | 2144 | 337824 |
| race | C++ | 60.111 | 15.167 | 0.033 | 1544 | 14464 |
| race | Go | 90.292 | 16.493 | 0.050 | 1788 | 1507488 |
| race | Kotlin/JVM | 4872.619 | 78.534 | 2.105 | 42212 | 5879956 |
| race | Python | — | 260.530 | 0.647 | 9456 | — |
| fib | Krygo native | 1.038 | 7.469 | 0.021 | 388 | 553 |
| fib | Krygo host | 51.144 | 7.751 | 0.029 | 1544 | 14464 |
| fib | Krygo wasm | 0.971 | 43.073 | 0.951 | 48100 | 267 |
| fib | Krygo rust | 666.196 | 10.123 | 0.319 | 2068 | 375096 |
| fib | Rust | 57.503 | 5.443 | 0.176 | 2168 | 337728 |
| fib | C++ | 79.675 | 2.800 | 0.026 | 1544 | 14464 |
| fib | Go | 90.215 | 9.427 | 0.152 | 1788 | 1507488 |
| fib | Kotlin/JVM | 4748.786 | 64.881 | 2.074 | 42008 | 5879802 |
| fib | Python | — | 137.379 | 0.222 | 9408 | — |
| primes | Krygo native | 1.055 | 117.632 | 0.038 | 388 | 657 |
| primes | Krygo host | 60.483 | 73.196 | 0.044 | 1544 | 14464 |
| primes | Krygo wasm | 1.121 | 279.706 | 1.229 | 49884 | 431 |
| primes | Krygo rust | 679.511 | 73.067 | 0.058 | 2196 | 375112 |
| primes | Rust | 65.188 | 73.417 | 0.072 | 2168 | 337896 |
| primes | C++ | 71.882 | 117.870 | 0.084 | 1544 | 14464 |
| primes | Go | 92.111 | 119.002 | 0.087 | 1788 | 1507488 |
| primes | Kotlin/JVM | 4874.204 | 179.038 | 0.699 | 42136 | 5879935 |
| primes | Python | — | 1892.751 | 2.932 | 9416 | — |
| laps | Krygo native | 179.183 | 13.995 | 0.041 | 1848 | 18816 |
| laps | Krygo rust | 792.317 | 20.534 | 0.051 | 2208 | 385816 |
| laps | Rust | 130.646 | 5.861 | 0.029 | 2244 | 346904 |
| laps | C++ | 301.153 | 6.543 | 0.031 | 3684 | 14560 |
| laps | Go | 94.901 | 6.087 | 0.251 | 2000 | 1527968 |
| laps | Kotlin/JVM | 5016.206 | 129.617 | 3.368 | 59492 | 5880506 |
| laps | Python | — | 50.588 | 0.091 | 9744 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.8.0
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- C++ — g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- Python — Python 3.12.16
- Node.js — v22.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-LTS)
- JVM — openjdk version "21.0.13.1" 2026-11-17 LTS
