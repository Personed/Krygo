/* Krygo host runtime. The generated translation unit owns the entire heap.
 * Collection occurs only at compiler-inserted safe points. Runtime functions
 * may allocate freely without registering intermediate C locals as roots. */
#if defined(__APPLE__)
/* Darwin hides O_NOFOLLOW in strict POSIX mode. Keep the link check. */
#define _DARWIN_C_SOURCE 1
#elif !defined(_WIN32)
#define _POSIX_C_SOURCE 200809L
#else
#define __USE_MINGW_ANSI_STDIO 1
#include <io.h>
#include <fcntl.h>
#endif
#include <stdbool.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <errno.h>
#include <time.h>
#ifdef KG_MATH
#include <math.h>
#endif

typedef struct Object Object;
typedef struct {
    enum { KG_UNIT, KG_INTVAL, KG_FLOATVAL, KG_BOOLEAN, KG_STRING, KG_SEQ, KG_MAP, KG_RECORD, KG_VARIANT } kind;
    union { int64_t i; double f; Object *obj; };
} V;
struct Object {
    Object *next, *gray;
    size_t bytes, len;
    const char *tag;
    bool marked, exclusive;
    uint32_t chars; /* Lazy scalar count for nonempty immutable strings. */
    V data[];
};
typedef struct Frame {
    struct Frame *parent;
    V *slots;
    size_t count;
} Frame;
static Frame *roots;
static Object *heap;
static size_t live, peak, cycles, threshold = 16384;
/* Keep recently used size classes and one detached text buffer. Object
 * headers track physical size separately from logical element counts. */
enum { QUANTUM = 16, SMALL_PAYLOAD = 512, CLASSES = SMALL_PAYLOAD/QUANTUM+1,
       CACHE_LIMIT = 128 * 1024, SCRATCH_LIMIT = 16 * 1024 };
typedef struct { Object *head; bool touched; } Bin;
static Bin spare[CLASSES];
static size_t cached, reused, reserved_peak, allocations;
static char *scratch;
static size_t scratch_cap, scratch_hits;
static bool profile_gc;
static uint64_t pause_ticks, max_pause_ticks;

static __attribute__((cold)) _Noreturn void die(const char *message) {
    fprintf(stderr, "krygo: %s\n", message);
    exit(1);
}
static void init_io(void) {
    profile_gc=getenv("KRYGO_GC_STATS")!=NULL;
#ifdef _WIN32
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
#endif
}
static size_t plus(size_t a, size_t b) {
    if (a > SIZE_MAX - b) die("size overflow");
    return a + b;
}
static void *reserve(void *p, size_t bytes) {
    void *q = realloc(p, bytes);
    if (!q) die("out of memory");
    return q;
}
static __attribute__((noinline)) V object(int kind, size_t len, size_t payload) {
    Bin *slot=NULL;
    if (payload<=SMALL_PAYLOAD) {
        size_t bin=(payload+QUANTUM-1)/QUANTUM;
        slot=&spare[bin];
        payload=bin*QUANTUM;
    }
    size_t bytes = plus(sizeof(Object),payload);
    Object *p;
    if (slot && slot->head) {
        p=slot->head;
        slot->head=p->next;
        cached-=bytes;
        slot->touched=true;
        reused++;
    } else {
        p=reserve(NULL,bytes);
        allocations++;
    }
    /* Reset the whole header, including string lengths and ownership flags.
     * Callers initialize the payload before the next safe point. */
    *p=(Object){.next=heap, .bytes=bytes, .len=len};
    heap=p;
    live=plus(live,bytes);
    if (live>peak) peak=live;
    size_t reserved=plus(live,cached+scratch_cap);
    if (reserved>reserved_peak) reserved_peak=reserved;
    return (V){.kind=kind, .obj=p};
}
static Object *mark(const V *v, Object *pending) {
    if (v->kind < KG_STRING || v->obj->marked) return pending;
    Object *p=v->obj;
    p->marked = true;
    if (v->kind==KG_STRING) return pending; /* Leaves have no children. */
    p->gray = pending;
    return p;
}
/* Keep the tracing and sweep loops optimized for speed even though polls
 * rarely enter them. GCC's cold attribute otherwise favors code size. */
static __attribute__((noinline)) void collect(void) {
    clock_t start=profile_gc ? clock() : 0;
    size_t before=live;
    Object *pending=NULL;
    for (Frame *f = roots; f; f = f->parent)
        for (size_t i=0; i<f->count; i++) pending=mark(&f->slots[i],pending);
    while (pending) {
        Object *p = pending;
        pending = p->gray;
        for (size_t i=0; i<p->len; i++) pending=mark(&p->data[i],pending);
    }
    /* There are only 33 size classes. Expire the cold lists directly
     * instead of maintaining another index of nonempty classes. */
    for (size_t i=0; i<CLASSES; i++) {
        if (roots && spare[i].touched) {
            spare[i].touched=false;
            continue;
        }
        while (spare[i].head) {
            Object *p=spare[i].head;
            spare[i].head=p->next;
            cached-=p->bytes;
            free(p);
        }
    }
    /* Walk the original chain once, relinking only survivors. In particular,
     * a long run of dead objects no longer updates the preceding link on
     * every iteration. Keep survivors in order and terminate the chain
     * before the next allocation or safe point. */
    Object **link = &heap;
    Object *p=heap;
    while (p) {
        Object *next=p->next;
        if (p->marked) {
            p->marked = false;
            *link=p;
            link = &p->next;
        } else {
            live -= p->bytes;
            size_t payload=p->bytes-sizeof(Object);
            if (roots && payload<=SMALL_PAYLOAD && cached+p->bytes<=CACHE_LIMIT-SCRATCH_LIMIT) {
                size_t bin=payload/QUANTUM;
                p->next=spare[bin].head;
                spare[bin].head=p;
                cached+=p->bytes;
            } else free(p);
        }
        p=next;
    }
    *link=NULL;
    cycles++;
    /* Keep short-lived objects in a small working set. Grow the interval
     * for mostly retained data to amortize walking the root graph. */
    size_t base=live<4096 ? 16384 : 32768;
    size_t room=plus(base,live>before/2 ? live/2 : live/4);
    threshold=plus(live,room);
    if (profile_gc) {
        clock_t end=clock();
        if (start!=(clock_t)-1 && end!=(clock_t)-1 && end>=start) {
            uint64_t ticks=(uint64_t)end-(uint64_t)start;
            pause_ticks+=ticks;
            if (ticks>max_pause_ticks) max_pause_ticks=ticks;
        }
    }
}
static void poll_heap(void) { if (__builtin_expect(live >= threshold, 0)) collect(); }
static V leave(Frame *frame, V result) {
    if (frame) roots = frame->parent;
    return result;
}
static uint64_t pause_us(uint64_t ticks) {
    if (CLOCKS_PER_SEC==1000000) return ticks;
    return (uint64_t)(ticks*(1000000.0/CLOCKS_PER_SEC)+0.5);
}
static __attribute__((cold)) void report_heap(void) {
    free(scratch);
    scratch=NULL;
    scratch_cap=0;
    if (profile_gc) {
        fprintf(stderr, "krygo pauses: total_us=%" PRIu64 " max_us=%" PRIu64 " allocations=%zu scratch_hits=%zu\n",
                pause_us(pause_ticks),pause_us(max_pause_ticks),allocations,scratch_hits);
        fprintf(stderr, "krygo gc: reused=%zu reserved_peak=%zu cached=%zu\n", reused,reserved_peak,cached);
    }
    if (getenv("KRYGO_MEMORY_STATS"))
        fprintf(stderr, "krygo memory: live=%zu peak=%zu collections=%zu\n", live,peak,cycles);
    if (live || roots || cached) die("unreleased roots");
}
static V unit(void) { return (V){0}; }
static V integer(int64_t n) { return (V){.kind=KG_INTVAL, .i=n}; }
static V floating(double n) { return (V){.kind=KG_FLOATVAL, .f=n}; }
static V k_bool(bool b) { return (V){.kind=KG_BOOLEAN, .i=b}; }
static V aggregate(int kind, size_t n) {
    if (n > SIZE_MAX / sizeof(V)) die("collection too large");
    V v = object(kind, n, n * sizeof(V));
    v.obj->tag = "";
    return v;
}
static V pack(int kind, const char *tag, size_t n, const V *items) {
    V v = aggregate(kind, n);
    v.obj->tag = tag;
    if (n) memcpy(v.obj->data, items, n * sizeof(V));
    return v;
}
static V repeat(V x, size_t n) {
    V v = aggregate(KG_SEQ, n);
    for (size_t i=0; i<n; i++) v.obj->data[i] = x;
    return v;
}
static V child(V v, size_t i) { return v.obj->data[i]; }
static size_t count(V v) { return v.obj->len / (v.kind==KG_MAP ? 2 : 1); }
static V item(V v, size_t i) { return child(v, v.kind==KG_MAP ? i*2 : i); }
static bool tagged(V v, const char *s) { return strcmp(v.obj->tag,s)==0; }
static V variant(const char *name, V x) { return pack(KG_VARIANT, name, 1, &x); }
static V some(V x) { return variant("Some", x); }
static V none(void) { return pack(KG_VARIANT,"None",0,NULL); }
static V ok(V x) { return variant("Ok", x); }
static V k_is_ok(V v) { return k_bool(tagged(v,"Ok")); }
static V k_is_some(V v) { return k_bool(tagged(v,"Some")); }
static bool success(V v) { return tagged(v,"Ok") || tagged(v,"Some"); }
static V k_unwrap(V v, V fallback) { return success(v) ? child(v,0) : fallback; }

static const char *arithmetic = "integer overflow or division by zero";
static V add(int64_t x, int64_t y) {
    int64_t z;
    if (__builtin_add_overflow(x,y,&z)) die(arithmetic);
    return integer(z);
}
static V sub(int64_t x, int64_t y) {
    int64_t z;
    if (__builtin_sub_overflow(x,y,&z)) die(arithmetic);
    return integer(z);
}
static V mul(int64_t x, int64_t y) {
    int64_t z;
    if (__builtin_mul_overflow(x,y,&z)) die(arithmetic);
    return integer(z);
}
static V divide(int64_t x, int64_t y) {
    if (!y || (x==INT64_MIN && y==-1)) die(arithmetic);
    return integer(x/y);
}
static V modulo(int64_t x, int64_t y) {
    if (!y || (x==INT64_MIN && y==-1)) die(arithmetic);
#if defined(__x86_64__)
    /* Use the narrower divider only for nonnegative operands that fit.
     * Keep constant divisors visible to the compiler's strength reduction. */
    if (!__builtin_constant_p(y) && ((uint64_t)x | (uint64_t)y)<=UINT32_MAX)
        return integer((uint32_t)x % (uint32_t)y);
#endif
    return integer(x%y);
}
static V k_math_min(V x,V y) { return x.i<=y.i ? x : y; }
static V k_math_max(V x,V y) { return x.i>=y.i ? x : y; }
static V k_math_abs(V x) {
    if (x.i==INT64_MIN) return none();
    return some(integer(x.i<0 ? -x.i : x.i));
}
static V k_math_clamp(V x, V a, V b) {
    return a.i>b.i ? none() : some(k_math_min(k_math_max(x,a),b));
}
#ifdef KG_MATH
static V k_math_sqrt(V x) {
    return x.f>=0 && isfinite(x.f) ? some(floating(sqrt(x.f))) : none();
}
#endif

#ifdef KG_TRACE
static void check_output(const char *,size_t);
static void completed_event(void);
static FILE *trace_file;
#else
static FILE *const trace_file=NULL;
#define check_output(s,n) ((void)0)
#define completed_event() ((void)0)
#endif
static V k_print_int(V v) {
    if (trace_file) {
        char buf[32];
        int len=snprintf(buf,sizeof buf,"%" PRId64,v.i);
        check_output(buf,(size_t)len);
    }
    if (printf("%" PRId64 "\n",v.i)<0 || fflush(stdout)) die("console write failed");
    completed_event();
    return unit();
}
static V k_print_bool(V v) {
    check_output(v.i?"true":"false",v.i?4:5);
    if (puts(v.i ? "true" : "false")==EOF || fflush(stdout)) die("console write failed");
    completed_event();
    return unit();
}
static V k_count(V v) { return integer((int64_t)count(v)); }

/* A literal stores its static bytes in tag. Heap strings have a null
 * tag and own their trailing bytes. Both representations include a NUL. */
static size_t byte_length(V x) { return x.obj->len; }
static const char *bytes(V x) {
    return x.obj->tag ? x.obj->tag : (const char *)x.obj->data;
}
static int compare(V a, V b) {
    if (a.kind!=KG_STRING) return (a.i>b.i) - (a.i<b.i);
    if (a.obj==b.obj) return 0;
    size_t n=byte_length(a), m=byte_length(b);
    int c=memcmp(bytes(a), bytes(b), n<m?n:m);
    return c ? c : (n>m)-(n<m);
}
static bool same_text(V a,V b) {
    return a.obj==b.obj || (byte_length(a)==byte_length(b) &&
                            !memcmp(bytes(a),bytes(b),byte_length(a)));
}
static bool equal(V a, V b) {
    if (a.kind!=b.kind) return false;
    switch (a.kind) {
        case KG_UNIT: return true;
        case KG_FLOATVAL: return a.f==b.f;
        case KG_INTVAL: case KG_BOOLEAN: return a.i==b.i;
        case KG_STRING: return same_text(a,b);
        default:
            if (a.obj->len!=b.obj->len || !tagged(a,b.obj->tag)) return false;
            for (size_t i=0; i<a.obj->len; i++)
                if (!equal(child(a,i),child(b,i))) return false;
            return true;
    }
}
static V k_assert(V v) {
    if (!v.i) die("assertion failed");
    return unit();
}
static V k_assert_eq(V a, V b) { return k_assert(k_bool(equal(a,b))); }
/* Keys are unique. An exact hit ends the search and a miss returns
 * the insertion offset in the interleaved key/value array. */
typedef struct { size_t at; bool found; } Position;
static __attribute__((noinline)) Position locate(V map, V key) {
    size_t lo=0, hi=map.obj->len/2;
    /* Ascending inserts and consecutive updates of the last key. */
    if (hi>=8) {
        int order=compare(child(map,map.obj->len-2),key);
        if (order<=0) return (Position){map.obj->len-(order==0?2:0),order==0};
        hi--;
    }
    while (lo<hi) {
        size_t mid=lo+(hi-lo)/2;
        int order=compare(child(map,2*mid),key);
        if (!order) return (Position){2*mid,true};
        if (order<0) lo=mid+1;
        else hi=mid;
    }
    return (Position){2*lo,false};
}
static const V *lookup(V v, V key) {
    if (v.kind==KG_MAP) {
        Position pos=locate(v,key);
        return pos.found ? &v.obj->data[pos.at+1] : NULL;
    }
    if (key.i<0 || (uint64_t)key.i>=count(v)) return NULL;
    return &v.obj->data[(size_t)key.i];
}
static V k_get(V v, V key) {
    const V *p=lookup(v,key);
    return p ? some(*p) : none();
}
static V k_index_or(V v, V key, V fallback) {
    return key.i>=0 && (uint64_t)key.i<v.obj->len ? child(v,(size_t)key.i) : fallback;
}
static V k_get_or(V v, V key, V fallback) {
    const V *p=lookup(v,key);
    return p ? *p : fallback;
}
static V k_contains(V v,V x) {
    if (v.kind==KG_MAP) return k_bool(locate(v,x).found);
    for (size_t i=0; i<count(v); i++) if (equal(item(v,i),x)) return k_bool(true);
    return k_bool(false);
}
static V k_set(V v, V key, V x) {
    if (key.i<0 || (uint64_t)key.i>=count(v)) return none();
    V copy=pack(KG_SEQ,"",count(v),v.obj->data);
    copy.obj->data[key.i]=x;
    return some(copy);
}
/* Only self-assignment helpers create exclusive buffers. Publishing a
 * collection as a value permanently retires that buffer from in-place use.
 * Spare slots are outside len, so the collector never marks them. */
static V share_collection(V v) {
    v.obj->exclusive=false;
    return v;
}
static __attribute__((noinline)) V editable(V v, size_t extra) {
    size_t n=v.obj->len, need=plus(n,extra);
    size_t capacity=(v.obj->bytes-sizeof(Object))/sizeof(V);
    if (v.obj->exclusive && capacity>=need) return v;
    /* Never realloc a linked object. The previous version remains valid
     * for any snapshot and will be reclaimed by the usual sweep. */
    /* A snapshot can outlive many updates. Start a detached copy with
     * four free slots. Repeated growth adds another eighth of its length. */
    size_t room=extra ? plus(n,plus(v.obj->exclusive ? n/8 : 0,4)) : n;
    V copy=aggregate(v.kind,room);
    if (n) memcpy(copy.obj->data,v.obj->data,n*sizeof(V));
    copy.obj->len=n;
    copy.obj->exclusive=true;
    return copy;
}
/* A counted loop with one append per iteration can size a fresh list
 * once. Keep the logical length at zero until each item is initialized. */
static V prepare_append(V v, int64_t first, int64_t last) {
    uint64_t n=(uint64_t)last-(uint64_t)first;
    if (last<=first || n<8 || n>65536 || v.obj->len) return v;
    V next=aggregate(KG_SEQ,(size_t)n);
    next.obj->len=0;
    next.obj->exclusive=true;
    return next;
}
static V assign_push(V v,V x) {
    v=editable(v,1);
    v.obj->data[v.obj->len++]=x;
    return v;
}
static V assign_set(V v,V key,V x) {
    if (key.i<0 || (uint64_t)key.i>=v.obj->len) return v;
    v=editable(v,0);
    v.obj->data[(size_t)key.i]=x;
    return v;
}
/* A literal is private until the last entry is installed. Reserve space
 * once, including duplicates, and expose only initialized entries to GC. */
static V map_builder(size_t entries) {
    V map=aggregate(KG_MAP,plus(entries,entries));
    map.obj->len=0;
    map.obj->exclusive=true;
    return map;
}
static V put_at(V v,V key,V x,Position pos) {
    size_t n=v.obj->len, at=pos.at;
    bool found=pos.found;
    v=editable(v,found ? 0 : 2);
    V *data=v.obj->data;
    if (!found) {
        if (at<n) memmove(data+at+2,data+at,(n-at)*sizeof(V));
        data[at]=key;
        v.obj->len=n+2;
    }
    data[at+1]=x;
    return v;
}
static V assign_put(V v,V key,V x) {
    return put_at(v,key,x,locate(v,key));
}
static V assign_remove(V v,V key) {
    Position pos=locate(v,key);
    if (!pos.found) return v;
    size_t n=v.obj->len, at=pos.at;
    v=editable(v,0);
    V *data=v.obj->data;
    if (at+2<n) memmove(data+at,data+at+2,(n-at-2)*sizeof(V));
    v.obj->len=n-2;
    return v;
}
static V k_push(V v, V x) {
    V copy=aggregate(KG_SEQ,plus(count(v),1));
    memcpy(copy.obj->data, v.obj->data, count(v)*sizeof(V));
    copy.obj->data[count(v)]=x;
    return copy;
}
static V update(V v, V key, V x, bool erase) {
    Position pos=locate(v,key);
    size_t n=v.obj->len, at=pos.at;
    bool found=pos.found;
    if (erase && !found) return v;
    size_t from=at+(found?2:0), to=at+(erase?0:2);
    V copy=aggregate(KG_MAP,plus(to,n-from));
    V *dst=copy.obj->data, *src=v.obj->data;
    memcpy(dst,src,at*sizeof(V));
    if (!erase) { dst[at]=key; dst[at+1]=x; }
    memcpy(dst+to,src+from,(n-from)*sizeof(V));
    return copy;
}
static V k_put(V v, V k, V x) { return update(v,k,x,false); }
static V k_remove(V v, V k) { return update(v,k,unit(),true); }
static V project_map(V v,size_t column) {
    V xs=aggregate(KG_SEQ,count(v));
    for (size_t i=0; i<count(v); i++) xs.obj->data[i]=child(v,2*i+column);
    return xs;
}
static V k_keys(V v) { return project_map(v,0); }
static V k_values(V v) { return project_map(v,1); }
