/* A parser error is represented internally by Unit, distinct from Json::Null.
 * Lengths are byte counts, including for keys containing U+0000. */
#define JSON_LIMIT 1048576
typedef struct { const char *s; size_t at, n; } Reader;
static bool take(Reader *r,const char *token) {
    size_t n=strlen(token);
    if (n>r->n-r->at || memcmp(r->s+r->at,token,n)) return false;
    r->at+=n;
    return true;
}
static char peek(Reader *r) { return r->s[r->at]; }
static void spaces(Reader *r) {
    while (peek(r)==' ' || peek(r)=='\n' || peek(r)=='\r' || peek(r)=='\t') r->at++;
}
static int hex_quad(Reader *r) {
    int v=0;
    for (int i=0; i<4; i++) {
        char c=peek(r);
        if (c>='0' && c<='9') v=v*16+c-'0';
        else if (c>='a' && c<='f') v=v*16+10+c-'a';
        else if (c>='A' && c<='F') v=v*16+10+c-'A';
        else return -1;
        r->at++;
    }
    return v;
}
static bool unicode_escape(Reader *r, Buffer *out) {
    int v=hex_quad(r);
    if (v<0 || (v>=0xdc00 && v<=0xdfff)) return false;
    if (v>=0xd800 && v<=0xdbff) {
        if (!take(r,"\\u")) return false;
        int low=hex_quad(r);
        if (low<0xdc00 || low>0xdfff) return false;
        v=0x10000+((v-0xd800)<<10)+(low-0xdc00);
    }
    if (v<128) put_byte(out,(char)v);
    else {
        int n=v<2048 ? 2 : v<65536 ? 3 : 4;
        put_byte(out,(char)((n==2?192:n==3?224:240)|(v>>(6*(n-1)))));
        for (int i=n-2; i>=0; i--) put_byte(out,(char)(128|((v>>(6*i))&63)));
    }
    return true;
}
static V read_string(Reader *r) {
    if (!take(r,"\"")) return unit();
    Buffer b={0};
    while (r->at<r->n) {
        unsigned char c=(unsigned char)r->s[r->at++];
        if (c=='"') return take_text(&b);
        if (c<32) break;
        if (c!='\\') { put_byte(&b,(char)c); continue; }
        if (take(r,"u")) {
            if (!unicode_escape(r,&b)) break;
        } else {
            const char *escapes="\"\\/bfnrt";
            const char *pair=strchr(escapes,peek(r));
            if (!peek(r) || !pair) break;
            put_byte(&b,"\"\\/\b\f\n\r\t"[pair-escapes]);
            r->at++;
        }
    }
    free(b.p);
    return unit();
}
static bool digits(Reader *r) {
    size_t start=r->at;
    while (peek(r)>='0' && peek(r)<='9') r->at++;
    return r->at!=start;
}
static V read_number(Reader *r) {
    size_t start=r->at;
    take(r,"-");
    if (!take(r,"0") && !digits(r)) return unit();
    bool fp=take(r,".");
    if (fp && !digits(r)) return unit();
    if (take(r,"e") || take(r,"E")) {
        fp=true;
        if (!take(r,"-")) take(r,"+");
        if (!digits(r)) return unit();
    }
    char *end;
    errno=0;
    if (fp) {
        double x=strtod(r->s+start,&end);
        if (end!=r->s+r->at || !isfinite(x)) return unit();
        return variant("Float",floating(x));
    }
    int64_t x=strtoll(r->s+start,&end,10);
    if (end!=r->s+r->at || errno==ERANGE) return unit();
    return variant("Int",integer(x));
}
static int order_pairs(const void *a,const void *b) {
    return compare(*(const V *)a,*(const V *)b);
}
static V read_value(Reader *r,unsigned depth) {
    spaces(r);
    if (take(r,"null")) return pack(KG_VARIANT,"Null",0,NULL);
    if (take(r,"true")) return variant("Bool",k_bool(true));
    if (take(r,"false")) return variant("Bool",k_bool(false));
    if (peek(r)=='"') {
        V s=read_string(r);
        return s.kind==KG_UNIT ? s : variant("String",s);
    }
    bool map=take(r,"{");
    if (!map && !take(r,"[")) return read_number(r);
    if (depth>=64) return unit();
    const char *end=map ? "}" : "]";
    Vector xs={0};
    spaces(r);
    if (!take(r,end)) {
        for (;;) {
            if (map) {
                spaces(r);
                V name=read_string(r);
                if (name.kind==KG_UNIT) goto bad;
                spaces(r);
                if (!take(r,":")) goto bad;
                insert_item(&xs,name);
            }
            V value=read_value(r,depth+1);
            if (value.kind==KG_UNIT) goto bad;
            insert_item(&xs,value);
            spaces(r);
            if (take(r,end)) break;
            if (!take(r,",")) goto bad;
        }
    }
    if (map && xs.n>2) {
        qsort(xs.p,xs.n/2,2*sizeof(V),order_pairs);
        for (size_t i=2; i<xs.n; i+=2)
            if (equal(xs.p[i-2],xs.p[i])) goto bad;
    }
    V out=variant(map?"Object":"Array",pack(map?KG_MAP:KG_SEQ,"",xs.n,xs.p));
    free(xs.p);
    return out;
bad:
    free(xs.p);
    return unit();
}
static V k_json_parse(V s) {
    if (byte_length(s)>JSON_LIMIT) return err("JSON exceeds 1 MiB");
    Reader r={bytes(s),0,byte_length(s)};
    V value=read_value(&r,0);
    spaces(&r);
    if (value.kind==KG_UNIT || r.at!=r.n) {
        char message[96];
        snprintf(message,sizeof message,"JSON at byte %zu: invalid value",r.at);
        return err(message);
    }
    return ok(value);
}
static bool quote_json(Buffer *out,V s) {
    put_byte(out,'"');
    for (size_t i=0; i<byte_length(s); i++) {
        if (out->n>JSON_LIMIT) return false;
        unsigned char c=(unsigned char)bytes(s)[i];
        const char *escapes="\"\\\b\f\n\r\t";
        const char *pair=c ? strchr(escapes,c) : NULL;
        if (pair) {
            put_byte(out,'\\');
            put_byte(out,"\"\\bfnrt"[pair-escapes]);
        } else if (c<32) {
            char buf[7];
            snprintf(buf,sizeof buf,"\\u%04x",(unsigned)c);
            append(out,buf,6);
        } else put_byte(out,(char)c);
    }
    put_byte(out,'"');
    return out->n<=JSON_LIMIT;
}
static bool encode_json(Buffer *out, V value, unsigned depth) {
    if (out->n>JSON_LIMIT) return false;
    if (tagged(value,"Null")) { append(out,"null",4); return true; }
    V x=child(value,0);
    if (x.kind==KG_STRING) return quote_json(out,x);
    if (x.kind==KG_MAP || x.kind==KG_SEQ) {
        if (depth>=64) return false;
        bool map=x.kind==KG_MAP;
        put_byte(out,map?'{':'[');
        for (size_t i=0; i<x.obj->len; i++) {
            if (i) put_byte(out,',');
            if (map) {
                if (!quote_json(out,child(x,i++))) return false;
                put_byte(out,':');
            }
            if (!encode_json(out,child(x,i),depth+1)) return false;
        }
        put_byte(out,map?'}':']');
    } else {
        if (x.kind==KG_FLOATVAL && !isfinite(x.f)) return false;
        V raw=x.kind==KG_FLOATVAL ? decimal(x.f,true) : k_str(x);
        append(out,bytes(raw),byte_length(raw));
    }
    return out->n<=JSON_LIMIT;
}
static V k_json_stringify(V value) {
    Buffer out={0};
    if (!encode_json(&out,value,0)) {
        free(out.p);
        return err("invalid JSON number, nesting or size");
    }
    return ok(take_text(&out));
}
static V k_json_field(V v,V k) { return tagged(v,"Object") ? k_get(child(v,0),k) : none(); }
static V k_json_at(V v,V k) { return tagged(v,"Array") ? k_get(child(v,0),k) : none(); }
static V k_json_int(V v) { return tagged(v,"Int") ? some(child(v,0)) : none(); }
static V k_json_float(V v) { return tagged(v,"Float") ? some(child(v,0)) : none(); }
static V k_json_bool(V v) { return tagged(v,"Bool") ? some(child(v,0)) : none(); }
static V k_json_string(V v) { return tagged(v,"String") ? some(child(v,0)) : none(); }
