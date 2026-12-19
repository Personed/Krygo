# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 7763 64-Core Processor · 4 available CPUs

Started 2026-12-19T15:02:16+00:00 · revision `dc966a48db54fa44bf60b7ad5ea0a96fcf33b7de`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.257 | 18.065 | 0.018 | 388 | 939 |
| race | Krygo host | 119.903 | 18.447 | 0.022 | 1544 | 17040 |
| race | Krygo wasm | 1.253 | 58.964 | 0.931 | 48680 | 454 |
| race | Krygo rust | 615.237 | 15.753 | 0.176 | 2128 | 375128 |
| race | Rust | 62.707 | 11.444 | 0.017 | 2168 | 337824 |
| race | C++ | 62.531 | 12.551 | 0.023 | 1544 | 14464 |
| race | Go | 96.892 | 13.540 | 0.064 | 1788 | 1507488 |
| race | Kotlin/JVM | 4583.184 | 71.691 | 0.338 | 42004 | 5879956 |
| race | Python | — | 254.083 | 1.644 | 9444 | — |
| fib | Krygo native | 1.233 | 12.375 | 0.037 | 388 | 653 |
| fib | Krygo host | 132.809 | 46.162 | 0.061 | 1544 | 17152 |
| fib | Krygo wasm | 1.220 | 43.540 | 4.281 | 48360 | 267 |
| fib | Krygo rust | 612.242 | 9.329 | 1.055 | 2192 | 375096 |
| fib | Rust | 59.616 | 5.095 | 0.006 | 2128 | 337728 |
| fib | C++ | 84.024 | 3.092 | 0.030 | 1544 | 14464 |
| fib | Go | 95.237 | 8.859 | 0.107 | 1788 | 1507488 |
| fib | Kotlin/JVM | 4526.344 | 62.036 | 2.408 | 41988 | 5879802 |
| fib | Python | — | 164.714 | 1.615 | 9424 | — |
| primes | Krygo native | 1.315 | 80.726 | 0.141 | 388 | 980 |
| primes | Krygo host | 134.682 | 141.384 | 0.292 | 1544 | 17120 |
| primes | Krygo wasm | 1.252 | 234.031 | 2.381 | 49920 | 453 |
| primes | Krygo rust | 612.723 | 66.386 | 0.067 | 2140 | 375112 |
| primes | Rust | 67.165 | 66.362 | 0.097 | 2128 | 337896 |
| primes | C++ | 75.721 | 76.362 | 0.024 | 1544 | 14464 |
| primes | Go | 94.876 | 77.668 | 0.053 | 1788 | 1507488 |
| primes | Kotlin/JVM | 4597.880 | 135.936 | 2.634 | 42084 | 5879935 |
| primes | Python | — | 2164.045 | 23.853 | 9448 | — |
| laps | Krygo native | 235.851 | 68.701 | 0.217 | 1844 | 21912 |
| laps | Krygo rust | 721.521 | 21.374 | 0.096 | 2208 | 385816 |
| laps | Rust | 126.910 | 5.440 | 0.031 | 2244 | 346904 |
| laps | C++ | 327.295 | 6.819 | 0.044 | 3552 | 14560 |
| laps | Go | 95.927 | 7.021 | 0.116 | 2000 | 1527968 |
| laps | Kotlin/JVM | 4793.172 | 136.482 | 3.607 | 59236 | 5880506 |
| laps | Python | — | 54.078 | 0.348 | 9736 | — |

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
