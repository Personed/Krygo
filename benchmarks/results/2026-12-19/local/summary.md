# Krygo compiler comparisons

Linux x86-64 6.18.64 · AMD EPYC 9V45 96-Core Processor · 9 available CPUs

Started 2026-12-19T15:01:47+00:00 · revision `dc966a48db54fa44bf60b7ad5ea0a96fcf33b7de`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.287 | 16.373 | 1.092 | — | 939 |
| race | Krygo host | 92.019 | 31.124 | 2.272 | 512 | 17120 |
| race | Krygo wasm | 2.376 | 74.467 | 6.874 | 40264 | 454 |
| race | Krygo rust | 478.147 | 17.083 | 2.883 | 1036 | 375136 |
| race | Rust | 49.642 | 8.978 | 0.634 | 944 | 337832 |
| race | C++ | 42.313 | 10.944 | 0.420 | 512 | 14472 |
| race | Go | 70.100 | 13.038 | 1.392 | 1908 | 1507488 |
| race | Kotlin/JVM | 3516.371 | 49.754 | 3.624 | 34484 | 5943280 |
| race | Python | — | 152.669 | 7.718 | 5888 | — |
| fib | Krygo native | 0.967 | 8.146 | 0.753 | — | 653 |
| fib | Krygo host | 99.928 | 38.283 | 1.384 | 512 | 17224 |
| fib | Krygo wasm | 1.029 | 50.293 | 4.049 | 40264 | 267 |
| fib | Krygo rust | 551.157 | 5.797 | 0.193 | 1036 | 375120 |
| fib | Rust | 42.214 | 3.612 | 0.088 | 1024 | 337736 |
| fib | C++ | 59.736 | 2.072 | 0.120 | 512 | 14472 |
| fib | Go | 76.637 | 7.361 | 1.192 | 1908 | 1507488 |
| fib | Kotlin/JVM | 3485.743 | 46.860 | 2.395 | 34228 | 5943126 |
| fib | Python | — | 109.007 | 2.696 | 5888 | — |
| primes | Krygo native | 1.049 | 66.291 | 2.860 | — | 980 |
| primes | Krygo host | 100.630 | 658.677 | 26.193 | 512 | 17232 |
| primes | Krygo wasm | 0.909 | 188.170 | 5.120 | 40392 | 453 |
| primes | Krygo rust | 511.858 | 54.425 | 1.274 | 1036 | 375120 |
| primes | Rust | 45.788 | 57.167 | 3.695 | 1056 | 337920 |
| primes | C++ | 54.538 | 70.282 | 7.352 | 512 | 14472 |
| primes | Go | 69.676 | 63.850 | 2.095 | 1908 | 1507488 |
| primes | Kotlin/JVM | 3617.155 | 105.563 | 5.685 | 34612 | 5943259 |
| primes | Python | — | 1200.672 | 17.754 | 5888 | — |
| laps | Krygo native | 171.562 | 32.931 | 1.971 | 640 | 22032 |
| laps | Krygo rust | 641.672 | 13.565 | 0.727 | 1052 | 385824 |
| laps | Rust | 95.420 | 3.381 | 0.161 | 1076 | 346912 |
| laps | C++ | 281.892 | 5.109 | 0.208 | 1536 | 14696 |
| laps | Go | 76.500 | 5.526 | 1.137 | 1992 | 1527968 |
| laps | Kotlin/JVM | 3768.545 | 84.161 | 6.825 | 56120 | 5943830 |
| laps | Python | — | 26.989 | 0.398 | 6016 | — |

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
