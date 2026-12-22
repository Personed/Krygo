/* Strings are UTF-8 byte ranges. A trailing zero is for C APIs only. */
typedef struct { char *p; size_t n, cap; bool borrowed; } Buffer;
static __attribute__((cold)) void grow_buffer(Buffer *b, size_t end) {
    if (!b->p && scratch && end<=scratch_cap) {
        b->p=scratch;
        b->cap=scratch_cap;
        scratch=NULL;
        scratch_cap=0;
        scratch_hits++;
        return;
    }
    b->cap=plus(end,plus(end/2,32));
    if (b->borrowed) {
        char *p=reserve(NULL,b->cap);
        memcpy(p,b->p,b->n);
        b->p=p;
        b->borrowed=false;
    } else b->p=reserve(b->p,b->cap);
}
/* Keep one copy of the checked range append. Single-byte writes in
 * Unicode conversion and JSON can bypass the general memcpy path. */
static __attribute__((noinline)) void append(Buffer *b, const char *s, size_t n) {
    if (!n) return;
    size_t end=plus(b->n,n);
    if (end>b->cap) grow_buffer(b,end);
    memcpy(b->p+b->n,s,n);
    b->n=end;
}
static void put_byte(Buffer *b, char c) {
    if (b->n==b->cap) grow_buffer(b,plus(b->n,1));
    b->p[b->n++]=c;
}
/* Only freshly allocated heap strings have writable storage. */
static char *storage(V v) { return (char *)v.obj->data; }
static __attribute__((noinline)) V fresh_text(size_t n) {
    V v=object(KG_STRING,n,plus(n,1));
    storage(v)[n]=0;
    return v;
}
static V text(const char *s, size_t n) {
    static Object empty={.tag="", .marked=true};
    if (!n) return (V){.kind=KG_STRING, .obj=&empty};
    V v=fresh_text(n);
    memcpy(storage(v),s,n);
    return v;
}
static V string(const char *s) { return text(s,strlen(s)); }
static V err(const char *s) { return variant("Err",string(s)); }
static void release_buffer(Buffer *b) {
    if (!b->borrowed && b->p) {
        if (!scratch && b->cap<=SCRATCH_LIMIT) {
            scratch=b->p;
            scratch_cap=b->cap;
            size_t reserved=plus(live,cached+scratch_cap);
            if (reserved>reserved_peak) reserved_peak=reserved;
        } else free(b->p);
    }
}
static V take_text(Buffer *b) {
    V t=text(b->p,b->n);
    release_buffer(b);
    return t;
}
static V concat(V a, V b) {
    if (!byte_length(a)) return b;
    if (!byte_length(b)) return a;
    V v=fresh_text(plus(byte_length(a),byte_length(b)));
    memcpy(storage(v),bytes(a),byte_length(a));
    memcpy(storage(v)+byte_length(a),bytes(b),byte_length(b));
    if (a.obj->chars && b.obj->chars && v.obj->len<=UINT32_MAX)
        v.obj->chars=a.obj->chars+b.obj->chars;
    return v;
}
/* Consume exactly one scalar. Reject surrogate code points, overlong forms
 * and incomplete input at the I/O boundary. */
static int decode(const char *s, size_t n, size_t *at) {
    unsigned c=(unsigned char)s[(*at)++];
    if (c<128) return (int)c;
    if (c<194 || c>244) return -1;
    int length=c<224 ? 2 : c<240 ? 3 : 4;
    c &= 127u >> length;
    for (int i=1; i<length; i++) {
        if (*at>=n) return -1;
        unsigned b=(unsigned char)s[(*at)++];
        if ((b & 192)!=128) return -1;
        c=(c<<6)|(b&63);
    }
    if ((length==3 && c<2048) || (length==4 && c<65536) ||
        (c>=0xd800 && c<=0xdfff) || c>0x10ffff) return -1;
    return (int)c;
}
static bool utf8(const char *p,size_t n) {
    for (size_t i=0; i<n;) {
        if ((unsigned char)p[i]<128) i++;
        else if (decode(p,n,&i)<0) return false;
    }
    return true;
}
/* Share both the cached check and the fallback scan across call sites. */
static __attribute__((noinline)) V k_len(V v) {
    if (v.obj->chars) return integer(v.obj->chars);
    size_t n=byte_length(v), len=n, i=0;
    const char *s=bytes(v);
    /* Count bytes other than 10xxxxxx. Each byte of bits is zero or one.
     * Multiplying by eight ones sums these flags in the high byte. memcpy
     * needs no alignment, and the sum is independent of byte order. */
    const uint64_t ones=UINT64_C(0x0101010101010101);
    for (; n-i>=8; i+=8) {
        uint64_t word;
        memcpy(&word,s+i,sizeof word);
        uint64_t bits=(word & ~(word<<1) & (ones<<7))>>7;
        len-=(size_t)((bits*ones)>>56);
    }
    for (; i<n; i++) len-=((s[i]&192)==128);
    if (len<=UINT32_MAX) v.obj->chars=(uint32_t)len;
    return integer((int64_t)len);
}
static bool whitespace(int c) {
    return (c>=9 && c<=13) || c==32 || c==133 || c==160 || c==0x1680 ||
           (c>=0x2000 && c<=0x200a) || c==0x2028 || c==0x2029 ||
           c==0x202f || c==0x205f || c==0x3000;
}
static V trim_text(V v, bool unique) {
    const char *s=bytes(v);
    size_t start=0, end=byte_length(v), removed=0;
    while (start<end) {
        size_t next=start;
        if (!whitespace(decode(s,end,&next))) break;
        start=next;
        removed++;
    }
    /* Valid UTF-8 lets us walk backwards to the start of the last scalar. */
    while (end>start) {
        size_t last=end-1;
        while (((unsigned char)s[last]&192)==128) last--;
        size_t at=last;
        if (!whitespace(decode(s,end,&at))) break;
        end=last;
        removed++;
    }
    if (!removed) return v;
    /* Only fresh multi-part joins proven to have no aliases reach here. */
    if (unique) {
        if (start) memmove(storage(v),s+start,end-start);
        v.obj->len=end-start;
        storage(v)[end-start]=0;
        if (v.obj->chars) v.obj->chars-=(uint32_t)removed;
        return v;
    }
    V trimmed=text(s+start,end-start);
    if (v.obj->chars && end>start) trimmed.obj->chars=v.obj->chars-(uint32_t)removed;
    return trimmed;
}
static V k_trim(V v) { return trim_text(v,false); }
static bool parse_integer(V v, int64_t *result) {
    const unsigned char *p=(const unsigned char *)bytes(v);
    size_t n=byte_length(v);
    if (!n) return false;
    bool negative=p[0]=='-';
    size_t i=negative || p[0]=='+';
    if (i==n) return false;
    // Accumulate the magnitude, including the extra unit for INT64_MIN.
    // Check before multiplying so even arbitrarily long input cannot wrap.
    uint64_t limit=(uint64_t)INT64_MAX+negative, x=0;
    for (; i<n; i++) {
        unsigned digit=(unsigned)p[i]-'0';
        if (digit>9 || x>limit/10 || (x==limit/10 && digit>limit%10)) return false;
        x=x*10+digit;
    }
    *result=x>(uint64_t)INT64_MAX ? INT64_MIN : negative ? -(int64_t)x : (int64_t)x;
    return true;
}
static V k_parse_int(V v) {
    int64_t x;
    return parse_integer(v,&x) ? ok(integer(x)) : err("invalid integer");
}
static V k_parse_int_or(V v,V fallback) {
    int64_t x;
    return parse_integer(v,&x) ? integer(x) : fallback;
}
#ifdef KG_MATH
/* Find a decimal precision that round-trips, expanding scientific notation
 * for console display. Json::Float retains a decimal point or exponent. */
static V decimal(double x, bool json) {
    if (isnan(x)) return string("NaN");
    if (isinf(x)) return string(x<0 ? "-inf" : "inf");
    char raw[64];
    for (int p=1; p<=17; p++) {
        snprintf(raw,sizeof raw,"%.*g",p,x);
        if (strtod(raw,NULL)==x) break;
    }
    char *e=strchr(raw,'e');
    if (!e) {
        if (json && !strchr(raw,'.')) strcat(raw,".0");
        return string(raw);
    }
    int exponent=atoi(e+1);
    *e=0;
    if (json && (exponent < -4 || exponent>=16)) {
        snprintf(e,sizeof(raw)-(size_t)(e-raw),"e%d",exponent);
        return string(raw);
    }
    char digits[32], *q=raw;
    Buffer b={0};
    if (*q=='-') { put_byte(&b,'-'); q++; }
    int n=0;
    for (; *q; q++) if (*q!='.') digits[n++]=*q;
    if (exponent<0) {
        append(&b,"0.",2);
        for (int i=-1; i>exponent; i--) put_byte(&b,'0');
        append(&b,digits,n);
    } else {
        for (int i=0; i<=exponent; i++) put_byte(&b,i<n?digits[i]:'0');
        if (n>exponent+1) {
            put_byte(&b,'.');
            append(&b,digits+exponent+1,n-exponent-1);
        } else if (json) append(&b,".0",2);
    }
    return take_text(&b);
}
#endif
static V k_str(V v) {
    if (v.kind==KG_STRING) return v;
    if (v.kind==KG_BOOLEAN) return string(v.i ? "true" : "false");
#ifdef KG_MATH
    if (v.kind==KG_FLOATVAL) return decimal(v.f,false);
#endif
    char buf[32];
    snprintf(buf,sizeof buf,"%" PRId64,v.i);
    return string(buf);
}
static V k_print_text(V v) {
    check_output(bytes(v),byte_length(v));
    if (fwrite(bytes(v),1,byte_length(v),stdout)!=byte_length(v) ||
        putchar('\n')==EOF || fflush(stdout)) die("console write failed");
    completed_event();
    return unit();
}
#ifdef KG_MATH
static V k_print_float(V value) { return k_print_text(decimal(value.f,false)); }
#endif
static int input_byte(void) {
#if defined(__APPLE__) || defined(__linux__)
    /* The C11 runtime is single-threaded and owns stdin. Keep stdio's
     * buffering and EOF handling without acquiring a lock per byte. */
    return getc_unlocked(stdin);
#else
    return getchar();
#endif
}
static V live_input(void) {
    /* Keep short lines on the stack. For long lines, spill whole chunks
     * and validate only after reassembly (a UTF-8 scalar can straddle chunks). */
    char line[256];
    size_t n=0;
    Buffer spill={0};
    int c;
    while ((c=input_byte())!=EOF && c!='\n') {
        if (n==sizeof line) {
            append(&spill,line,n);
            n=0;
        }
        line[n++]=(char)c;
    }
    if (ferror(stdin)) die("console read failed");
    if (c==EOF && !n && !spill.n) die("unexpected end of input");
    if (c=='\n' && n && line[n-1]=='\r') n--;
    if (spill.n) {
        append(&spill,line,n);
        n=spill.n;
    }
    const char *data=spill.p ? spill.p : line;
    if (!utf8(data,n)) {
        free(spill.p);
        die("invalid UTF-8 input");
    }
    V value=text(data,n);
    release_buffer(&spill);
    return value;
}
/* Text parts are immutable. Allocate the final string once. */
static __attribute__((noinline)) V join_strings(const V *parts,size_t n,const char *sep,size_t width,uint32_t sep_chars) {
    if (!n) return string("");
    if (n==1) return parts[0];
    /* Preserve cached scalar counts without forcing a scan of unknown inputs.
     * A zero count denotes either the empty string or an uncached length. */
    size_t size=0, chars=0;
    bool known=!width || sep_chars;
    for (size_t i=0; i<n; i++) {
        size_t bytes_i=byte_length(parts[i]);
        size=plus(size,plus(i ? width : 0,bytes_i));
        uint32_t count_i=parts[i].obj->chars;
        known &= !bytes_i || count_i;
        chars+=count_i;
    }
    V v=fresh_text(size);
    if (known && size<=UINT32_MAX) v.obj->chars=(uint32_t)(chars+(n-1)*sep_chars);
    char *out=storage(v);
    for (size_t i=0; i<n; i++) {
        if (i && width) {
            memcpy(out,sep,width);
            out+=width;
        }
        memcpy(out,bytes(parts[i]),byte_length(parts[i]));
        out+=byte_length(parts[i]);
    }
    return v;
}
static V join_parts(const V *parts,size_t n,V sep) {
    return join_strings(parts,n,bytes(sep),byte_length(sep),sep.obj->chars);
}
static V k_text_join(V parts,V sep) {
    return join_strings(parts.obj->data,count(parts),bytes(sep),byte_length(sep),sep.obj->chars);
}
static V join_values(V *parts,size_t n) {
    for (size_t i=0; i<n; i++) parts[i]=k_str(parts[i]);
    return join_strings(parts,n,"",0,0);
}
static bool at_text(V s,V sub,size_t i) {
    return byte_length(sub)<=byte_length(s)-i && !memcmp(bytes(s)+i,bytes(sub),byte_length(sub));
}
static V k_text_starts_with(V s,V sub) { return k_bool(at_text(s,sub,0)); }
static V k_text_ends_with(V s,V sub) {
    return k_bool(byte_length(sub)<=byte_length(s) && at_text(s,sub,byte_length(s)-byte_length(sub)));
}
/* For a nonempty needle, the byte length of s denotes no match. A
 * valid UTF-8 needle can only begin at a scalar boundary. */
static size_t find_text(V s,V sub,size_t start) {
    const char *p=bytes(s), *q=bytes(sub);
    size_t n=byte_length(s), m=byte_length(sub);
    while (m<=n-start) {
        const char *hit=memchr(p+start,(unsigned char)q[0],n-start-m+1);
        if (!hit) break;
        if (m==1 || !memcmp(hit,q,m)) return (size_t)(hit-p);
        start=(size_t)(hit-p)+1;
    }
    return n;
}
static V k_text_contains(V s,V sub) {
    return k_bool(!byte_length(sub) || find_text(s,sub,0)<byte_length(s));
}
typedef struct { V *p; size_t n, cap; } Vector;
static void insert_item(Vector *xs, V v) {
    if (xs->n==xs->cap) {
        xs->cap=plus(xs->cap,plus(8,xs->cap/2));
        if (xs->cap>SIZE_MAX/sizeof(V)) die("collection too large");
        xs->p=reserve(xs->p,xs->cap*sizeof(V));
    }
    xs->p[xs->n++]=v;
}
static V split_scalars(V s) {
    size_t n=byte_length(s);
    size_t chars=(size_t)k_len(s).i;
    V xs=aggregate(KG_SEQ,plus(chars,2));
    xs.obj->data[0]=xs.obj->data[chars+1]=string("");
    size_t at=0;
    for (size_t i=1; i<=chars; i++) {
        size_t start=at;
        decode(bytes(s),n,&at);
        xs.obj->data[i]=text(bytes(s)+start,at-start);
    }
    return xs;
}
static V split(V s,V sep,bool lines) {
    size_t n=byte_length(s), m=byte_length(sep);
    /* Remember the first few boundaries while sizing the list. Short
     * records need only one scan, long ones use bounded stack space. */
    enum { SAVED = 8 };
    size_t ends[SAVED], fields=0, start=0;
    for (size_t at; (at=find_text(s,sep,start))<n; start=at+m) {
        if (fields<SAVED) ends[fields]=at;
        fields++;
    }
    if (!lines || start<n) {
        if (fields<SAVED) ends[fields]=n;
        fields++;
    }
    V xs=aggregate(KG_SEQ,fields);
    start=0;
    for (size_t i=0; i<fields; i++) {
        size_t at=i<SAVED ? ends[i] : find_text(s,sep,start);
        size_t end=at;
        if (lines && at<n && end>start && bytes(s)[end-1]=='\r') end--;
        xs.obj->data[i]=(!start && end==n) ? s : text(bytes(s)+start,end-start);
        if (at==n) break;
        start=at+m;
    }
    return xs;
}
static V k_split_nonempty(V s,V sep) { return split(s,sep,false); }
static V k_split(V s,V sep) {
    return byte_length(sep) ? k_split_nonempty(s,sep) : split_scalars(s);
}
static V k_text_lines(V s) {
    static Object lf={.tag="\n", .len=1, .marked=true};
    return split(s,(V){.kind=KG_STRING, .obj=&lf},true);
}
/* Equal nonzero byte widths preserve every match offset. Search the
 * original string and patch one fresh copy, even for overlapping needles. */
static V k_replace_fixed(V s, V from, V to) {
    if (same_text(from,to)) return s;
    size_t at=find_text(s,from,0);
    if (at==byte_length(s)) return s;
    /* Single-byte UTF-8 strings are ASCII. Substitution cannot change
     * scalar boundaries, even next to a multibyte character or NUL.
     * Copy, replace and count in one pass over the immutable input. */
    if (byte_length(from)==1) {
        size_t n=byte_length(s), chars=n;
        V result=fresh_text(n);
        char *dst=storage(result);
        const char *src=bytes(s);
        char a=bytes(from)[0], b=bytes(to)[0];
        for (size_t i=0; i<n; i++) {
            char c=src[i];
            dst[i]=c==a ? b : c;
            chars-=((unsigned char)c&192)==128;
        }
        if (chars<=UINT32_MAX) result.obj->chars=(uint32_t)chars;
        return result;
    }
    V v=text(bytes(s),byte_length(s));
    do {
        memcpy(storage(v)+at,bytes(to),byte_length(from));
        at=find_text(s,from,at+byte_length(from));
    } while (at<byte_length(s));
    return v;
}
static V k_text_replace(V s, V from, V to) {
    if (!byte_length(from)) {
        /* Insert at scalar boundaries, including both ends. */
        if (!byte_length(to)) return s;
        size_t gaps=plus((size_t)k_len(s).i,1);
        if (gaps>SIZE_MAX/byte_length(to)) die("size overflow");
        V result=fresh_text(plus(byte_length(s),gaps*byte_length(to)));
        char *dst=storage(result);
        size_t at=0;
        for (;;) {
            memcpy(dst,bytes(to),byte_length(to));
            dst+=byte_length(to);
            if (at==byte_length(s)) break;
            size_t start=at;
            decode(bytes(s),byte_length(s),&at);
            memcpy(dst,bytes(s)+start,at-start);
            dst+=at-start;
        }
        return result;
    }
    if (byte_length(from)==byte_length(to)) return k_replace_fixed(s,from,to);
    size_t at=find_text(s,from,0);
    if (at==byte_length(s)) return s;
    char small[128];
    Buffer out={.p=small, .cap=sizeof small, .borrowed=true};
    size_t start=0;
    do {
        append(&out,bytes(s)+start,at-start);
        append(&out,bytes(to),byte_length(to));
        start=at+byte_length(from);
        at=find_text(s,from,start);
    } while (at<byte_length(s));
    append(&out,bytes(s)+start,byte_length(s)-start);
    return take_text(&out);
}
