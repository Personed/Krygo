#include <cstdint>
#include <cstdio>
#include <cinttypes>

int64_t fib(int64_t n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main() {
    std::printf("%" PRId64 "\n", fib(31));
}
