# Krygo compiler comparisons

Linux x86-64 7.0.0-1021-aws · Intel(R) Xeon(R) 6975P-C · 4 available CPUs

Started 2026-12-19T21:00:57+00:00 · revision `f6aba1a3b6e2d61479e9e6d7323cd2a3c0f0fc07`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 0.795 | 13.341 | 0.009 | 388 | 726 |
| race | Krygo host | 42.493 | 12.123 | 0.045 | 1544 | 14464 |
| race | Krygo wasm | 0.829 | 44.763 | 3.178 | 48300 | 402 |
| race | Krygo rust | 507.754 | 15.844 | 0.134 | 2188 | 375128 |
| race | Rust | 48.649 | 10.167 | 0.019 | 2228 | 337824 |
| race | C++ | 44.787 | 11.827 | 0.038 | 1544 | 14464 |
| race | Go | 69.768 | 12.617 | 0.023 | 1788 | 1507488 |
| race | Kotlin/JVM | 3735.385 | 55.914 | 2.390 | 42236 | 5879956 |
| race | Python | — | 190.411 | 1.009 | 9456 | — |
| fib | Krygo native | 0.782 | 5.308 | 0.014 | 388 | 553 |
| fib | Krygo host | 38.333 | 5.568 | 0.025 | 1544 | 14464 |
| fib | Krygo wasm | 0.766 | 33.066 | 1.450 | 48108 | 267 |
| fib | Krygo rust | 506.427 | 6.473 | 0.125 | 2068 | 375096 |
| fib | Rust | 46.138 | 4.205 | 0.074 | 2144 | 337728 |
| fib | C++ | 60.317 | 2.210 | 0.036 | 1544 | 14464 |
| fib | Go | 70.090 | 6.611 | 0.059 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3566.404 | 42.632 | 0.914 | 41944 | 5879802 |
| fib | Python | — | 105.304 | 0.182 | 9456 | — |
| primes | Krygo native | 0.822 | 90.863 | 0.084 | 388 | 657 |
| primes | Krygo host | 44.015 | 56.526 | 0.138 | 1544 | 14464 |
| primes | Krygo wasm | 0.807 | 215.466 | 2.317 | 49956 | 431 |
| primes | Krygo rust | 507.106 | 56.219 | 0.151 | 2192 | 375112 |
| primes | Rust | 49.913 | 56.697 | 0.049 | 2228 | 337896 |
| primes | C++ | 52.043 | 91.079 | 0.135 | 1544 | 14464 |
| primes | Go | 67.701 | 91.741 | 0.186 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3689.525 | 133.363 | 1.362 | 42212 | 5879935 |
| primes | Python | — | 1419.795 | 2.777 | 9456 | — |
| laps | Krygo native | 134.589 | 10.517 | 0.049 | 1848 | 18816 |
| laps | Krygo rust | 590.165 | 14.599 | 0.057 | 2208 | 385816 |
| laps | Rust | 101.469 | 4.345 | 0.019 | 2260 | 346904 |
| laps | C++ | 226.371 | 4.951 | 0.033 | 3648 | 14560 |
| laps | Go | 67.468 | 4.372 | 0.046 | 1872 | 1527968 |
| laps | Kotlin/JVM | 3707.255 | 90.758 | 0.373 | 59520 | 5880506 |
| laps | Python | — | 36.833 | 0.067 | 9980 | — |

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
