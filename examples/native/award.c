#include <stdint.h>

// The example passes a small nonnegative score and a positive multiplier.
int64_t award(int64_t points, int64_t multiplier) {
    if (points < 0 || multiplier <= 0 || points > INT64_MAX / multiplier) {
        return 0;
    }
    return points * multiplier;
}
