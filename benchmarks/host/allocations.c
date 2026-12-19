/* Link only into the diagnostic build. GNU ld wraps the generated C
 * program's allocator calls, excluding calls internal to shared libraries. */
#include <stdio.h>
#include <stdlib.h>

void *__real_malloc(size_t);
void *__real_calloc(size_t, size_t);
void *__real_realloc(void *, size_t);

static size_t calls, requested;

void *__wrap_malloc(size_t n) {
    ++calls;
    requested += n;
    return __real_malloc(n);
}

void *__wrap_calloc(size_t n, size_t size) {
    ++calls;
    requested += n * size;
    return __real_calloc(n, size);
}

void *__wrap_realloc(void *p, size_t n) {
    ++calls;
    requested += n;
    return __real_realloc(p, n);
}

__attribute__((destructor)) static void report(void) {
    fprintf(stderr, "allocator calls=%zu requested=%zu\n", calls, requested);
}
