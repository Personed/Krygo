# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V74 80-Core Processor · 4 available CPUs

Started 2026-12-19T19:01:50+00:00 · revision `05c99282581890b3f51601fbe1cf7b616090e582`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.210 | 17.414 | 0.043 | 388 | 939 |
| race | Krygo host | 72.873 | 11.922 | 0.099 | 1544 | 14464 |
| race | Krygo wasm | 1.202 | 57.177 | 1.092 | 48604 | 454 |
| race | Krygo rust | 560.878 | 15.246 | 0.268 | 2192 | 375128 |
| race | Rust | 62.900 | 10.906 | 0.099 | 2112 | 337824 |
| race | C++ | 60.168 | 11.814 | 0.110 | 1544 | 14464 |
| race | Go | 89.406 | 12.970 | 0.084 | 1788 | 1507488 |
| race | Kotlin/JVM | 4146.890 | 67.866 | 1.620 | 42216 | 5879956 |
| race | Python | — | 273.510 | 6.375 | 9444 | — |
| fib | Krygo native | 1.185 | 11.218 | 0.103 | 388 | 653 |
| fib | Krygo host | 68.497 | 7.459 | 0.034 | 1544 | 14464 |
| fib | Krygo wasm | 1.150 | 41.353 | 0.680 | 48188 | 267 |
| fib | Krygo rust | 550.922 | 8.654 | 0.194 | 2196 | 375096 |
| fib | Rust | 58.986 | 4.975 | 0.050 | 2168 | 337728 |
| fib | C++ | 76.820 | 2.693 | 0.033 | 1544 | 14464 |
| fib | Go | 91.678 | 8.531 | 0.243 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3928.195 | 55.424 | 1.100 | 42072 | 5879802 |
| fib | Python | — | 145.089 | 1.916 | 9444 | — |
| primes | Krygo native | 1.231 | 78.499 | 0.625 | 388 | 980 |
| primes | Krygo host | 76.119 | 65.827 | 0.609 | 1544 | 14464 |
| primes | Krygo wasm | 1.249 | 211.162 | 4.807 | 49944 | 453 |
| primes | Krygo rust | 560.956 | 65.935 | 0.473 | 2132 | 375112 |
| primes | Rust | 65.544 | 66.248 | 0.654 | 2124 | 337896 |
| primes | C++ | 69.763 | 75.432 | 0.566 | 1544 | 14464 |
| primes | Go | 88.346 | 76.791 | 0.559 | 1916 | 1507488 |
| primes | Kotlin/JVM | 3983.593 | 128.878 | 0.363 | 42248 | 5879935 |
| primes | Python | — | 2160.647 | 34.630 | 9444 | — |
| laps | Krygo native | 167.836 | 21.468 | 0.272 | 1848 | 18816 |
| laps | Krygo rust | 655.910 | 18.378 | 0.203 | 2208 | 385816 |
| laps | Rust | 121.921 | 4.855 | 0.055 | 2256 | 346904 |
| laps | C++ | 290.693 | 6.416 | 0.025 | 3640 | 14560 |
| laps | Go | 90.434 | 6.083 | 0.048 | 1872 | 1527968 |
| laps | Kotlin/JVM | 4246.088 | 123.346 | 1.461 | 59712 | 5880506 |
| laps | Python | — | 49.110 | 1.032 | 9736 | — |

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
