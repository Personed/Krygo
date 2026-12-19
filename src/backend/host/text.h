/* Strings are UTF-8 byte ranges. A trailing zero is for C APIs only. */
typedef struct { char *p; size_t n, cap; } Buffer;
static void append(Buffer *b, const char *s, size_t n) {
    if (!n) return;
    size_t end=plus(b->n,n);
    if (end>b->cap) {
        b->cap=plus(end,plus(end/2,32));
        b->p=reserve(b->p,b->cap);
    }
    memcpy(b->p+b->n,s,n);
    b->n=end;
}
static void put_byte(Buffer *b, char c) { append(b,&c,1); }
static V text(const char *s, size_t n) {
    V v=object(KG_STRING,n,plus(n,1));
    if (s && n) memcpy(bytes(v),s,n);
    bytes(v)[n]=0;
    return v;
}
static V string(const char *s) { return text(s,strlen(s)); }
static V err(const char *s) { return variant("Err",string(s)); }
static V take_text(Buffer *b) {
    V t=text(b->p,b->n);
    free(b->p);
    return t;
}
static V concat(V a, V b) {
    V v=text(NULL,plus(count(a),count(b)));
    memcpy(bytes(v),bytes(a),count(a));
    memcpy(bytes(v)+count(a),bytes(b),count(b));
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
    for (size_t i=0; i<n;) if (decode(p,n,&i)<0) return false;
    return true;
}
static V k_len(V v) {
    if (v.kind!=KG_STRING) return integer((int64_t)count(v));
    size_t len=0;
    for (size_t i=0; i<count(v); i++) len+=((bytes(v)[i]&192)!=128);
    return integer((int64_t)len);
}
static bool whitespace(int c) {
    return (c>=9 && c<=13) || c==32 || c==133 || c==160 || c==0x1680 ||
           (c>=0x2000 && c<=0x200a) || c==0x2028 || c==0x2029 ||
           c==0x202f || c==0x205f || c==0x3000;
}
static V k_trim(V v) {
    size_t start=0,end=0;
    for (size_t i=0; i<count(v);) {
        int c=decode(bytes(v),count(v),&i);
        if (!whitespace(c)) end=i;
        else if (!end) start=i;
    }
    return end ? text(bytes(v)+start,end-start) : string("");
}
static V k_parse_int(V v) {
    const char *p=bytes(v);
    size_t n=count(v);
    const char *error="invalid integer";
    if (!n || (*p!='-' && *p!='+' && (*p<'0' || *p>'9'))) return err(error);
    char *end;
    errno=0;
    int64_t value=strtoll(p,&end,10);
    if (errno==ERANGE || end!=p+n) return err(error);
    return ok(integer(value));
}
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
static V k_str(V v) {
    if (v.kind==KG_STRING) return v;
    if (v.kind==KG_BOOLEAN) return string(v.i ? "true" : "false");
    if (v.kind==KG_FLOATVAL) return decimal(v.f,false);
    char buf[32];
    snprintf(buf,sizeof buf,"%" PRId64,v.i);
    return string(buf);
}
static V k_print(V value) {
    V v=k_str(value);
    if (fwrite(bytes(v),1,count(v),stdout)!=count(v) ||
        putchar('\n')==EOF || fflush(stdout)) die("console write failed");
    return unit();
}
static V k_input(void) {
    Buffer b={0};
    int c;
    while ((c=getchar())!=EOF && c!='\n') put_byte(&b,(char)c);
    if (ferror(stdin)) die("console read failed");
    if (c==EOF && !b.n) die("unexpected end of input");
    if (c=='\n' && b.n && b.p[b.n-1]=='\r') b.n--;
    if (!utf8(b.p,b.n)) die("invalid UTF-8 input");
    return take_text(&b);
}
static V k_text_join(V parts,V sep) {
    Buffer b={0};
    for (size_t i=0; i<count(parts); i++) {
        V part=k_str(child(parts,i));
        if (i) append(&b,bytes(sep),count(sep));
        append(&b,bytes(part),count(part));
    }
    return take_text(&b);
}
static V join_values(V v) { return k_text_join(v,string("")); }
static bool at_text(V s,V sub,size_t i) {
    return count(sub)<=count(s)-i && !memcmp(bytes(s)+i,bytes(sub),count(sub));
}
static V k_text_starts_with(V s,V sub) { return k_bool(at_text(s,sub,0)); }
static V k_text_ends_with(V s,V sub) {
    return k_bool(count(sub)<=count(s) && at_text(s,sub,count(s)-count(sub)));
}
static V k_text_contains(V s,V sub) {
    for (size_t i=0; i<=count(s); i++) if (at_text(s,sub,i)) return k_bool(true);
    return k_bool(false);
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
static V split(V s,V sep,bool lines) {
    Vector xs={0};
    size_t start=0;
    for (size_t i=0; i<=count(s);) {
        if (!at_text(s,sep,i)) { i++; continue; }
        size_t end=i;
        if (lines && end>start && bytes(s)[end-1]=='\r') end--;
        insert_item(&xs,text(bytes(s)+start,end-start));
        start=i+count(sep);
        if (count(sep)) i=start;
        else if (i==count(s)) break;
        else decode(bytes(s),count(s),&i);
    }
    if (!lines || start<count(s)) insert_item(&xs,text(bytes(s)+start,count(s)-start));
    V v=pack(KG_SEQ,"",xs.n,xs.p);
    free(xs.p);
    return v;
}
static V k_split(V s,V sep) { return split(s,sep,false); }
static V k_text_lines(V s) { return split(s,string("\n"),true); }
static V k_text_replace(V s, V from, V to) {
    return k_text_join(k_split(s,from),to);
}
