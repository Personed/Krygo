# Krygo compiler comparisons

Linux x86-64 7.0.0-1024-azure · AMD EPYC 9V45 96-Core Processor · 4 available CPUs

Started 2026-12-19T19:49:55+00:00 · revision `1003163a74ffe7251060f540dcaefecea906b76b`

Median of three builds and 9 fresh processes after warm-up. Run time includes startup. MAD is the median absolute deviation of run times. Every invocation produced the expected output.

| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| race | Krygo native | 1.035 | 16.335 | 0.315 | 388 | 939 |
| race | Krygo host | 46.149 | 10.866 | 0.119 | 1544 | 14464 |
| race | Krygo wasm | 1.093 | 47.828 | 1.268 | 48540 | 454 |
| race | Krygo rust | 471.572 | 14.075 | 0.412 | 2092 | 375128 |
| race | Rust | 59.982 | 8.265 | 0.077 | 2128 | 337824 |
| race | C++ | 53.166 | 10.203 | 0.154 | 1544 | 14464 |
| race | Go | 77.908 | 11.692 | 0.220 | 1788 | 1507488 |
| race | Kotlin/JVM | 3429.704 | 57.995 | 0.862 | 42200 | 5879956 |
| race | Python | — | 149.454 | 3.924 | 9408 | — |
| fib | Krygo native | 1.093 | 7.761 | 0.111 | 388 | 653 |
| fib | Krygo host | 40.522 | 5.597 | 0.106 | 1544 | 14464 |
| fib | Krygo wasm | 0.985 | 31.884 | 0.788 | 48256 | 267 |
| fib | Krygo rust | 459.795 | 6.791 | 0.384 | 2068 | 375096 |
| fib | Rust | 54.950 | 3.860 | 0.107 | 2144 | 337728 |
| fib | C++ | 65.341 | 1.922 | 0.037 | 1544 | 14464 |
| fib | Go | 75.848 | 6.367 | 0.176 | 1788 | 1507488 |
| fib | Kotlin/JVM | 3276.704 | 46.685 | 1.638 | 42136 | 5879802 |
| fib | Python | — | 99.263 | 2.319 | 9448 | — |
| primes | Krygo native | 1.082 | 65.281 | 1.012 | 388 | 980 |
| primes | Krygo host | 49.655 | 52.631 | 1.163 | 1544 | 14464 |
| primes | Krygo wasm | 1.071 | 159.820 | 4.333 | 49880 | 453 |
| primes | Krygo rust | 476.604 | 53.424 | 0.683 | 2124 | 375112 |
| primes | Rust | 62.014 | 54.671 | 1.538 | 2104 | 337896 |
| primes | C++ | 58.069 | 61.376 | 1.421 | 1544 | 14464 |
| primes | Go | 80.566 | 62.859 | 1.142 | 1788 | 1507488 |
| primes | Kotlin/JVM | 3524.427 | 105.586 | 1.637 | 42244 | 5879935 |
| primes | Python | — | 1241.003 | 28.280 | 9448 | — |
| laps | Krygo native | 128.471 | 8.368 | 0.058 | 1848 | 18816 |
| laps | Krygo rust | 571.941 | 12.775 | 0.177 | 2208 | 385816 |
| laps | Rust | 109.631 | 3.238 | 0.063 | 2244 | 346904 |
| laps | C++ | 222.352 | 4.476 | 0.029 | 3692 | 14560 |
| laps | Go | 73.581 | 4.429 | 0.094 | 2000 | 1527968 |
| laps | Kotlin/JVM | 3462.091 | 93.816 | 1.096 | 59264 | 5880506 |
| laps | Python | — | 33.843 | 0.410 | 9712 | — |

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
