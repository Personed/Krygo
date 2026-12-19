#include <cinttypes>
#include <cstdio>

int64_t count_primes(int64_t limit) {
    if (limit < 2) return 0;
    int64_t count = 1;
    for (int64_t n = 3; n <= limit; n += 2) {
        int64_t d = 3;
        while (d * d <= n && n % d != 0) d += 2;
        if (d * d > n) ++count;
    }
    return count;
}

int main() {
    std::printf("%" PRId64 "\n", count_primes(1000000));
}
