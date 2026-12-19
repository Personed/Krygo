# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T19:56:19+00:00 · revision `8227553625314ed1c688273b020b76421855ddcc`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.075 | 15.623 | 0.017 | 388 | 930 |
| race | Krygo host | 51.804 | 10.863 | 0.018 | 1544 | 14464 |
| race | Krygo wasm | 1.109 | 54.771 | 2.920 | 48600 | 454 |
| race | Krygo rust | 510.221 | 13.665 | 0.086 | 2148 | 375128 |
| race | Rust | 57.558 | 10.066 | 0.042 | 2152 | 337824 |
| race | C++ | 54.675 | 10.832 | 0.035 | 1544 | 14464 |
| race | Go | 82.701 | 11.962 | 0.052 | 1788 | 1507488 |
| race | Kotlin/JVM | 3854.645 | 63.901 | 1.861 | 42180 | 5879956 |
| race | Python | — | 257.192 | 1.973 | 9448 | — |
| fib | Krygo native | 1.071 | 10.122 | 0.018 | 388 | 653 |
| fib | Krygo host | 47.562 | 6.702 | 0.014 | 1544 | 14464 |
| fib | Krygo wasm | 1.043 | 37.363 | 0.660 | 48120 | 267 |
| fib | Krygo rust | 518.214 | 7.672 | 0.264 | 2192 | 375096 |
| fib | Rust | 57.405 | 4.389 | 0.047 | 2128 | 337728 |
| fib | C++ | 72.963 | 2.397 | 0.009 | 1544 | 14464 |
| fib | Go | 83.485 | 7.821 | 0.093 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3649.521 | 50.862 | 2.417 | 42168 | 5879802 |
| fib | Python | — | 130.059 | 1.401 | 9448 | — |
| primes | Krygo native | 1.104 | 71.030 | 0.055 | 388 | 970 |
| primes | Krygo host | 53.413 | 58.633 | 0.027 | 1544 | 14464 |
| primes | Krygo wasm | 1.112 | 189.029 | 5.313 | 49992 | 453 |
| primes | Krygo rust | 506.664 | 58.442 | 0.038 | 2088 | 375112 |
| primes | Rust | 60.431 | 58.386 | 0.018 | 2116 | 337896 |
| primes | C++ | 65.545 | 67.026 | 0.022 | 1544 | 14464 |
| primes | Go | 81.531 | 68.592 | 0.026 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3707.725 | 117.407 | 1.884 | 42268 | 5879935 |
| primes | Python | — | 1987.441 | 18.465 | 9436 | — |
| laps | Krygo native | 147.930 | 11.526 | 0.027 | 1848 | 18816 |
| laps | Krygo rust | 600.973 | 16.088 | 0.139 | 2208 | 385816 |
| laps | Rust | 111.128 | 4.270 | 0.056 | 2244 | 346904 |
| laps | C++ | 263.206 | 5.706 | 0.046 | 3660 | 14560 |
| laps | Go | 85.892 | 5.366 | 0.122 | 1872 | 1527968 |
| laps | Kotlin/JVM | 3960.981 | 108.020 | 0.678 | 59624 | 5880506 |
| laps | Python | — | 43.592 | 0.690 | 9736 | — |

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
