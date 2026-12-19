#include <cstdint>
#include <cstdio>
#include <cinttypes>

int64_t simulate(int64_t rounds) {
    int64_t pace = 7, total = 0;
    for (int64_t i = 0; i < rounds; ++i) {
        pace = (pace * 37 + i) % 1000003;
        if (pace < 250000) {
            total += 3;
        } else if (pace < 500000) {
            total += 2;
        } else {
            total += 1;
        }
    }
    return total;
}

int main() {
    std::printf("%" PRId64 "\n", simulate(2000000));
}
