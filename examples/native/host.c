#include <inttypes.h>
#include <stdio.h>
#include "cup.h"

int main(void) {
    int64_t score = cup_total(1, 2, 1);
    printf("%" PRId64 "\n", score);
    return score == 68 ? 0 : 1;
}
