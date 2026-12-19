typedef struct { int code; const char *mapping; } Case;
static V convert(V x,const Case *table,size_t n,bool upper) {
    const char *s=bytes(x);
    size_t len=count(x), start=0;
    Buffer out={0};
    for (size_t i=0; i<len;) {
        size_t begin=i;
        unsigned char c=(unsigned char)s[i];
        if (c<128) {
            i++;
            unsigned char first=upper ? 'a' : 'A';
            if (c<first || c>first+25) continue;
            append(&out,s+start,begin-start);
            put_byte(&out,(char)(c-first+(upper ? 'A' : 'a')));
        } else {
            int scalar=decode(s,len,&i);
            size_t lo=0, hi=n;
            while (lo<hi) {
                size_t m=lo+(hi-lo)/2;
                if (table[m].code<scalar) lo=m+1;
                else hi=m;
            }
            if (lo==n || table[lo].code!=scalar) continue;
            append(&out,s+start,begin-start);
            append(&out,table[lo].mapping,strlen(table[lo].mapping));
        }
        start=i;
    }
    if (!start) return x;
    append(&out,s+start,len-start);
    return take_text(&out);
}
