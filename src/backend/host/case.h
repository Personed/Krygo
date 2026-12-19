/* Sorted, non-overlapping ranges produced by build.rs. A stride of two
 * skips unchanged scalars between alternating upper and lower letters. */
typedef struct {
    uint32_t first, last;
    uint16_t offset;
    uint8_t step, width;
} Case;
static V convert(V x,const Case *table,size_t n,const char *data,bool upper) {
    const char *s=bytes(x);
    size_t len=byte_length(x), start=0;
    /* Spill only when the transformed bytes actually exceed the buffer.
     * A single scalar can expand to several characters. */
    char small[128];
    Buffer out={.p=small, .cap=sizeof small, .borrowed=true};
    for (size_t i=0; i<len;) {
        size_t begin=i;
        unsigned char c=(unsigned char)s[i];
        if (c<128) {
            i++;
            unsigned char first=upper ? 'a' : 'A';
            if (c<first || c>first+25) continue;
            if (begin>start) append(&out,s+start,begin-start);
            put_byte(&out,(char)(c-first+(upper ? 'A' : 'a')));
        } else {
            uint32_t scalar=(uint32_t)decode(s,len,&i);
            size_t lo=0, hi=n;
            while (lo<hi) {
                size_t m=lo+(hi-lo)/2;
                if (table[m].last<scalar) lo=m+1;
                else hi=m;
            }
            if (lo==n || scalar<table[lo].first) continue;
            const Case *run=&table[lo];
            uint32_t pos=scalar-run->first;
            if (run->step==2) {
                if (pos&1) continue;
                pos/=2;
            }
            if (begin>start) append(&out,s+start,begin-start);
            append(&out,data+run->offset+pos*run->width,run->width);
        }
        start=i;
    }
    if (!start) return x;
    append(&out,s+start,len-start);
    return take_text(&out);
}
