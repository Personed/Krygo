# Krygo compiler comparisons

Linux x86-64 6.18.64 · AMD EPYC 9V45 96-Core Processor · 1 available CPUs

Started 2026-12-19T16:10:48+00:00 · revision `c1fabe6afd4a7801a0efed3fc581ff6cbf8bd4af`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 2.517 | 15.999 | 0.186 | — | 939 |
| race | Krygo host | 68.264 | 10.193 | 0.174 | 512 | 14512 |
| race | Krygo wasm | 2.554 | 70.673 | 1.906 | 40976 | 454 |
| race | Krygo rust | 788.996 | 13.829 | 0.137 | 1028 | 375136 |
| race | Rust | 57.825 | 8.430 | 0.175 | 1072 | 337832 |
| race | C++ | 58.032 | 10.426 | 0.107 | 512 | 14472 |
| race | Go | 96.016 | 11.804 | 0.292 | 1780 | 1507488 |
| race | Kotlin/JVM | 6366.751 | 55.009 | 1.167 | 32716 | 5943280 |
| race | Python | — | 137.551 | 2.181 | 5888 | — |
| fib | Krygo native | 0.864 | 7.394 | 0.176 | — | 653 |
| fib | Krygo host | 49.476 | 5.525 | 0.152 | 512 | 14512 |
| fib | Krygo wasm | 1.982 | 57.449 | 1.931 | 41060 | 267 |
| fib | Krygo rust | 635.823 | 5.806 | 0.184 | 944 | 375120 |
| fib | Rust | 41.009 | 3.576 | 0.159 | 944 | 337736 |
| fib | C++ | 55.617 | 1.925 | 0.104 | 512 | 14472 |
| fib | Go | 71.658 | 6.914 | 0.202 | 1780 | 1507488 |
| fib | Kotlin/JVM | 5525.927 | 43.185 | 1.884 | 32588 | 5943126 |
| fib | Python | — | 112.189 | 2.447 | 5888 | — |
| primes | Krygo native | 2.028 | 66.924 | 1.132 | — | 980 |
| primes | Krygo host | 57.128 | 55.993 | 1.237 | 512 | 14512 |
| primes | Krygo wasm | 0.984 | 189.655 | 5.855 | 41056 | 453 |
| primes | Krygo rust | 636.627 | 55.203 | 1.105 | 948 | 375120 |
| primes | Rust | 44.293 | 55.976 | 0.899 | 1072 | 337920 |
| primes | C++ | 44.180 | 63.320 | 2.794 | 512 | 14472 |
| primes | Go | 73.332 | 65.928 | 2.504 | 1780 | 1507488 |
| primes | Kotlin/JVM | 5738.245 | 109.814 | 4.240 | 32716 | 5943259 |
| primes | Python | — | 1190.399 | 13.521 | 5888 | — |
| laps | Krygo native | 122.645 | 14.432 | 0.475 | 640 | 18944 |
| laps | Krygo rust | 715.467 | 14.047 | 0.577 | 1056 | 385824 |
| laps | Rust | 93.710 | 3.330 | 0.105 | 1072 | 346912 |
| laps | C++ | 217.364 | 4.876 | 0.159 | 1536 | 14696 |
| laps | Go | 77.571 | 4.586 | 0.102 | 1864 | 1527968 |
| laps | Kotlin/JVM | 6292.532 | 153.751 | 3.947 | 53708 | 5943830 |
| laps | Python | — | 28.378 | 0.377 | 6016 | — |

Krygo native emits direct ELF for the scalar cases and uses C11 for laps. Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. Python runs from source. Zero median peak RSS is shown as unavailable.

## Tool versions

- Krygo — krygo 0.7.1
- Rust — rustc 1.100.1 (20ddd0171 2026-11-25)
- Go — go version go1.27.5 linux/amd64
- C — cc (Debian 14.2.0-19) 14.2.0
- C++ — g++ (Debian 14.2.0-19) 14.2.0
- Python — Python 3.12.16
- Node.js — v24.24.0
- Kotlin — kotlinc-jvm 2.5.0 (JRE 21.0.13.1+2-1-deb13u1-Debian)
- JVM — openjdk version "21.0.13.1" 2026-11-17
