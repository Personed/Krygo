# Krygo compiler comparisons

Linux x86-64 7.0.0-1021-aws · Intel(R) Xeon(R) 6975P-C · 4 available CPUs

Started 2026-12-19T15:26:23+00:00 · revision `870386eac3165e2bb7ff56eed9ad1817dfd26d8f`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 0.818 | 20.470 | 0.017 | 388 | 939 |
| race | Krygo host | 82.775 | 15.430 | 0.016 | 1544 | 17040 |
| race | Krygo wasm | 0.863 | 51.483 | 0.475 | 49016 | 454 |
| race | Krygo rust | 500.328 | 15.611 | 0.081 | 2108 | 375128 |
| race | Rust | 48.834 | 10.001 | 0.030 | 2144 | 337824 |
| race | C++ | 42.560 | 11.674 | 0.044 | 1544 | 14464 |
| race | Go | 68.068 | 12.433 | 0.035 | 1788 | 1507488 |
| race | Kotlin/JVM | 3518.194 | 56.850 | 2.185 | 42224 | 5879956 |
| race | Python | — | 188.887 | 1.337 | 9456 | — |
| fib | Krygo native | 0.768 | 7.067 | 0.019 | 388 | 653 |
| fib | Krygo host | 90.974 | 5.695 | 0.005 | 1544 | 17200 |
| fib | Krygo wasm | 0.740 | 31.320 | 1.071 | 48256 | 267 |
| fib | Krygo rust | 491.268 | 6.556 | 0.105 | 2092 | 375096 |
| fib | Rust | 39.020 | 4.148 | 0.099 | 2168 | 337728 |
| fib | C++ | 55.070 | 2.184 | 0.035 | 1544 | 14464 |
| fib | Go | 63.021 | 6.600 | 0.034 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3429.386 | 42.319 | 1.079 | 41792 | 5879802 |
| fib | Python | — | 104.716 | 0.173 | 9452 | — |
| primes | Krygo native | 0.836 | 90.685 | 0.052 | 388 | 980 |
| primes | Krygo host | 81.477 | 90.491 | 0.052 | 1544 | 17040 |
| primes | Krygo wasm | 0.788 | 213.807 | 2.085 | 49952 | 453 |
| primes | Krygo rust | 492.789 | 55.799 | 0.037 | 2192 | 375112 |
| primes | Rust | 44.474 | 55.961 | 0.038 | 2112 | 337896 |
| primes | C++ | 48.018 | 90.346 | 0.108 | 1544 | 14464 |
| primes | Go | 62.705 | 90.844 | 0.083 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3455.466 | 130.862 | 2.880 | 42200 | 5879935 |
| primes | Python | — | 1409.283 | 2.482 | 9456 | — |
| laps | Krygo native | 195.024 | 19.560 | 0.049 | 1852 | 26336 |
| laps | Krygo rust | 581.093 | 14.407 | 0.029 | 2208 | 385816 |
| laps | Rust | 90.158 | 4.243 | 0.039 | 2232 | 346904 |
| laps | C++ | 220.462 | 4.845 | 0.021 | 3708 | 14560 |
| laps | Go | 64.517 | 4.215 | 0.042 | 1872 | 1527968 |
| laps | Kotlin/JVM | 3611.740 | 88.714 | 1.322 | 59408 | 5880506 |
| laps | Python | — | 36.195 | 0.180 | 9984 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.0
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- C++ — g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- Python — Python 3.12.16
- Node.js — v22.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-LTS)
- JVM — openjdk version "21.0.13.1" 2026-11-17 LTS
