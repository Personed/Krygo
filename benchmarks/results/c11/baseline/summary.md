# Krygo compiler comparisons

Linux x86-64 6.18.64 · AMD EPYC 9V45 96-Core Processor · 9 available CPUs

Started 2026-12-19T15:17:39+00:00 · revision `cc9f53b4040e6b3ead95dc25641a312ad406ddf9`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.107 | 16.589 | 0.660 | — | 939 |
| race | Krygo host | 88.753 | 29.393 | 0.594 | 512 | 17120 |
| race | Krygo wasm | 0.988 | 68.292 | 5.571 | 40392 | 454 |
| race | Krygo rust | 489.688 | 14.702 | 0.756 | 928 | 375136 |
| race | Rust | 58.547 | 8.441 | 0.344 | 944 | 337832 |
| race | C++ | 46.179 | 10.703 | 0.329 | 512 | 14472 |
| race | Go | 74.604 | 10.950 | 0.168 | 1908 | 1507488 |
| race | Kotlin/JVM | 3806.081 | 51.103 | 3.593 | 34360 | 5943280 |
| race | Python | — | 136.284 | 3.070 | 5888 | — |
| fib | Krygo native | 0.917 | 7.657 | 0.362 | — | 653 |
| fib | Krygo host | 95.997 | 39.396 | 1.782 | 512 | 17224 |
| fib | Krygo wasm | 1.021 | 55.413 | 2.970 | 40264 | 267 |
| fib | Krygo rust | 490.242 | 5.911 | 0.205 | 1036 | 375120 |
| fib | Rust | 41.351 | 3.585 | 0.068 | 1048 | 337736 |
| fib | C++ | 55.053 | 2.100 | 0.104 | 512 | 14472 |
| fib | Go | 83.458 | 6.131 | 0.288 | 1908 | 1507488 |
| fib | Kotlin/JVM | 3490.774 | 48.633 | 4.322 | 34104 | 5943126 |
| fib | Python | — | 110.459 | 2.342 | 5888 | — |
| primes | Krygo native | 1.035 | 67.450 | 1.799 | — | 980 |
| primes | Krygo host | 117.531 | 646.151 | 16.938 | 512 | 17232 |
| primes | Krygo wasm | 1.069 | 200.641 | 15.837 | 40140 | 453 |
| primes | Krygo rust | 538.168 | 54.383 | 0.575 | 908 | 375120 |
| primes | Rust | 59.565 | 56.893 | 1.040 | 1024 | 337920 |
| primes | C++ | 50.989 | 61.826 | 1.053 | 512 | 14472 |
| primes | Go | 72.362 | 63.912 | 2.357 | 1908 | 1507488 |
| primes | Kotlin/JVM | 3624.960 | 105.801 | 3.409 | 34484 | 5943259 |
| primes | Python | — | 1176.600 | 19.613 | 5888 | — |
| laps | Krygo native | 179.067 | 33.370 | 1.284 | 640 | 22032 |
| laps | Krygo rust | 638.046 | 13.815 | 0.513 | 1044 | 385824 |
| laps | Rust | 98.917 | 3.393 | 0.158 | 1076 | 346928 |
| laps | C++ | 306.381 | 5.012 | 0.350 | 1536 | 14696 |
| laps | Go | 70.208 | 4.016 | 0.153 | 1992 | 1527968 |
| laps | Kotlin/JVM | 4099.148 | 85.366 | 2.824 | 55864 | 5943830 |
| laps | Python | — | 29.263 | 1.748 | 6016 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.0
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Debian 14.2.0-19) 14.2.0
- C++ — g++ (Debian 14.2.0-19) 14.2.0
- Python — Python 3.12.16
- Node.js — v24.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-1-deb13u1-Debian)
- JVM — openjdk version "21.0.13.1" 2026-11-17
