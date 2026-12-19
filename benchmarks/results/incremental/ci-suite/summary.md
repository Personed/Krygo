# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T21:35:48+00:00 · revision `f927e329963c0e883a61a2e38f25339d46456ee7`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.073 | 8.601 | 0.013 | 388 | 726 |
| race | Krygo host | 51.044 | 10.857 | 0.022 | 1544 | 14464 |
| race | Krygo wasm | 1.057 | 43.170 | 0.782 | 48324 | 402 |
| race | Krygo rust | 517.456 | 13.782 | 0.113 | 2196 | 375128 |
| race | Rust | 58.227 | 10.051 | 0.010 | 2076 | 337824 |
| race | C++ | 53.222 | 10.841 | 0.049 | 1544 | 14464 |
| race | Go | 85.886 | 11.870 | 0.035 | 1788 | 1507488 |
| race | Kotlin/JVM | 3828.160 | 62.876 | 0.785 | 42308 | 5879956 |
| race | Python | — | 249.932 | 7.586 | 9456 | — |
| fib | Krygo native | 1.036 | 6.376 | 0.010 | 388 | 553 |
| fib | Krygo host | 47.198 | 6.704 | 0.015 | 1544 | 14464 |
| fib | Krygo wasm | 1.047 | 36.521 | 0.823 | 48180 | 267 |
| fib | Krygo rust | 520.677 | 7.694 | 0.301 | 2120 | 375096 |
| fib | Rust | 56.231 | 4.362 | 0.017 | 2168 | 337728 |
| fib | C++ | 240.050 | 2.379 | 0.014 | 1544 | 14464 |
| fib | Go | 83.214 | 7.877 | 0.051 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3560.512 | 49.229 | 0.660 | 42168 | 5879802 |
| fib | Python | — | 131.531 | 0.863 | 9456 | — |
| primes | Krygo native | 1.076 | 66.835 | 0.016 | 388 | 657 |
| primes | Krygo host | 53.332 | 58.600 | 0.045 | 1544 | 14464 |
| primes | Krygo wasm | 1.055 | 184.563 | 2.034 | 49972 | 431 |
| primes | Krygo rust | 507.657 | 58.404 | 0.014 | 2176 | 375112 |
| primes | Rust | 59.918 | 58.421 | 0.021 | 2104 | 337896 |
| primes | C++ | 66.430 | 67.025 | 0.025 | 1544 | 14464 |
| primes | Go | 78.295 | 68.545 | 0.022 | 1916 | 1507488 |
| primes | Kotlin/JVM | 3631.520 | 116.787 | 2.420 | 42328 | 5879935 |
| primes | Python | — | 1977.793 | 58.918 | 9456 | — |
| laps | Krygo native | 147.810 | 11.531 | 0.037 | 1848 | 18816 |
| laps | Krygo rust | 590.567 | 16.120 | 0.069 | 2208 | 385816 |
| laps | Rust | 109.834 | 4.240 | 0.022 | 2256 | 346904 |
| laps | C++ | 256.811 | 5.660 | 0.041 | 3676 | 14560 |
| laps | Go | 82.680 | 5.354 | 0.050 | 1936 | 1527968 |
| laps | Kotlin/JVM | 3857.640 | 110.058 | 0.440 | 59604 | 5880506 |
| laps | Python | — | 43.156 | 0.457 | 9744 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.9.0
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- C++ — g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- Python — Python 3.12.16
- Node.js — v22.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-LTS)
- JVM — openjdk version "21.0.13.1" 2026-11-17 LTS
