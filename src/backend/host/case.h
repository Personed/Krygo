typedef struct { int code; const char *mapping; } Case;
static V convert(V x,const Case *table,size_t n) {
    Buffer out={0};
    for (size_t i=0; i<count(x);) {
        size_t begin=i, lo=0, hi=n;
        int c=decode(bytes(x),count(x),&i);
        while (lo<hi) {
            size_t m=lo+(hi-lo)/2;
            if (table[m].code<c) lo=m+1;
            else hi=m;
        }
        if (lo<n && table[lo].code==c) append(&out,table[lo].mapping,strlen(table[lo].mapping));
        else append(&out,bytes(x)+begin,i-begin);
    }
    return take_text(&out);
}
