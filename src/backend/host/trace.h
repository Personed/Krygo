/* Portable krygo-trace 1. Keep all bytes length-delimited, including NUL.
 * Replay reads stdin only for explicit debugger commands. */
#ifdef KG_TRACE
static size_t event_id, source_line, source_column;
#define KG_SITE(l,c) do { source_line=(l); source_column=(c); } while (0)
static _Noreturn void mismatch(const char *reason) {
    fprintf(stderr,"krygo: %s at event %zu (line %zu:%zu)\n",
            reason,event_id,source_line,source_column);
    exit(1);
}
static _Noreturn void stop_replay(size_t count) {
    fprintf(stderr,"replay stopped after %zu event%s (partial replay)\n",count,count==1?"":"s");
    exit(0);
}
static void completed_event(void) {
    if (replay_until && event_id==replay_until) stop_replay(event_id);
}
static void replay_prompt(const char *kind) {
    fprintf(stderr,"event %zu %s at line %zu:%zu",event_id,kind,source_line,source_column);
    for (;;) {
        fputs(" [Enter] step  [c] continue  [q] quit\n",stderr);
        int first=fgetc(stdin);
        if (first==EOF) die("unexpected end of replay commands");
        int next=first=='\n' ? first : fgetc(stdin);
        if (next=='\r') next=fgetc(stdin);
        if (next=='\n' || next==EOF) {
            if (first=='\n' || first=='\r') return;
            if (first=='c') { replay_step=false; return; }
            if (first=='q') stop_replay(event_id-1);
        }
        while (next!='\n' && next!=EOF) next=fgetc(stdin);
        fputs("unknown replay command",stderr);
    }
}
static int unhex(int c) {
    if ('0'<=c && c<='9') return c-'0';
    if ('a'<=c && c<='f') return c-'a'+10;
    if ('A'<=c && c<='F') return c-'A'+10;
    mismatch("invalid trace encoding");
    return 0;
}
/* Like stdin, only this single-threaded runtime consumes the trace. */
static int trace_byte(void) {
#if defined(__APPLE__) || defined(__linux__)
    return getc_unlocked(trace_file);
#else
    return fgetc(trace_file);
#endif
}
static void next_line(int c) {
    if (c=='\r') c=trace_byte();
    if (c!='\n' && c!=EOF) mismatch("invalid trace line");
}
static __attribute__((noinline)) Buffer read_event_into(const char *kind,Buffer b) {
    ++event_id;
    if (replay_step && strcmp(kind,"end")) replay_prompt(kind);
    while (*kind) if (trace_byte()!=*kind++) mismatch("replay mismatch");
    if (trace_byte()!='\t') mismatch("invalid event");
    for (;;) {
        int c=trace_byte();
        if (c==EOF || c=='\n' || c=='\r') { next_line(c); break; }
        int h=unhex(c);
        put_byte(&b,(char)(16*h+unhex(trace_byte())));
    }
    if (ferror(trace_file) || (b.n && !utf8(b.p,b.n))) mismatch("invalid trace text");
    return b;
}
static Buffer read_event(const char *kind) {
    return read_event_into(kind,(Buffer){0});
}
static __attribute__((cold,noinline)) void write_event(const char *kind,const char *s,size_t n) {
    static const char digits[]="0123456789abcdef";
    ++event_id;
    fprintf(trace_file,"%s\t",kind);
    for (size_t i=0; i<n; ++i) {
        unsigned char b=(unsigned char)s[i];
        fputc(digits[b>>4],trace_file);
        fputc(digits[b&15],trace_file);
    }
    if (fputc('\n',trace_file)==EOF || ferror(trace_file)) die("trace write failed");
}
static void finish_trace(void) {
    if (!trace_file) return;
    if (replaying) {
        Buffer end=read_event("end");
        if (end.n || fgetc(trace_file)!=EOF || ferror(trace_file)) mismatch("invalid trace terminator");
        if (replay_until) die("--until is past the last recorded event");
        fprintf(stderr,"replay verified (%zu events)\n",event_id-1);
    } else write_event("end","",0);
    if (fclose(trace_file)) die("trace close failed");
}
static void check_output(const char *s,size_t n) {
    if (!trace_file) return;
    if (replaying) {
        /* Preserve full decoding and UTF-8 validation without allocating a
         * heap buffer for each scalar or short line. Larger events spill. */
        char local[256];
        Buffer b=read_event_into("out",(Buffer){.p=local,.cap=sizeof local,.borrowed=true});
        if (n!=b.n || (n && memcmp(s,b.p,n))) mismatch("output mismatch");
        if (!b.borrowed) free(b.p);
    } else write_event("out",s,n);
}
static V k_input(void) {
    if (replaying) {
        char local[256];
        Buffer b=read_event_into("in",(Buffer){.p=local,.cap=sizeof local,.borrowed=true});
        V result=take_text(&b);
        completed_event();
        return result;
    }
    V result=live_input();
    if (trace_file) write_event("in",bytes(result),byte_length(result));
    return result;
}
enum FileOp { READ_TEXT, EXISTS, WRITE_TEXT, CREATE_TEXT };
static V live_file(enum FileOp op,V path,V data) {
    if (op==READ_TEXT) return live_read(path);
    if (op==EXISTS) return live_exists(path);
    return save(path,data,op==CREATE_TEXT);
}
static void argument(Buffer *b,V input) {
    char prefix[32];
    int len=snprintf(prefix,sizeof prefix,"%zu:",byte_length(input));
    append(b,prefix,(size_t)len);
    append(b,bytes(input),byte_length(input));
}
static V file_event(enum FileOp op,V path,V data) {
    static const char *names[]={"fs.read","fs.exists","fs.write","fs.create"};
    bool writing=op==WRITE_TEXT || op==CREATE_TEXT;
    if (writing && byte_length(data)>FILE_LIMIT) return err("file exceeds 1 MiB");
    if (!trace_file) return live_file(op,path,data);
    Buffer request={0};
    argument(&request,path);
    if (writing) argument(&request,data);
    V result;
    if (replaying) {
        Buffer b=read_event(names[op]);
        if (b.n<=request.n || memcmp(request.p,b.p,request.n)) mismatch("file arguments changed");
        char status=b.p[request.n];
        const char *s=b.p+request.n+1;
        size_t n=b.n-request.n-1;
        if (status=='-') result=variant("Err",text(s,n));
        else if (status!='+' || (writing && n) || n>FILE_LIMIT) mismatch("invalid file result");
        else if (writing) result=ok(integer((int64_t)byte_length(data)));
        else if (op==READ_TEXT) result=ok(text(s,n));
        else if (n==4 && !memcmp(s,"true",4)) result=ok(k_bool(true));
        else if (n==5 && !memcmp(s,"false",5)) result=ok(k_bool(false));
        else mismatch("invalid exists result");
        free(b.p);
    } else {
        result=live_file(op,path,data);
        bool pass=tagged(result,"Ok");
        V v=child(result,0);
        put_byte(&request,pass?'+':'-');
        if (!pass || op==READ_TEXT) append(&request,bytes(v),byte_length(v));
        else if (op==EXISTS) append(&request,v.i?"true":"false",v.i?4:5);
        write_event(names[op],request.p,request.n);
    }
    free(request.p);
    completed_event();
    return result;
}
static V k_fs_write(V path,V data) { return file_event(WRITE_TEXT,path,data); }
static V k_fs_create(V path,V data) { return file_event(CREATE_TEXT,path,data); }
static V k_fs_read(V path) { return file_event(READ_TEXT,path,unit()); }
static V k_fs_exists(V path) { return file_event(EXISTS,path,unit()); }

#else
#define KG_SITE(l,c) ((void)0)
#define finish_trace() ((void)0)
#define k_input live_input
#define k_fs_read live_read
#define k_fs_exists live_exists
#define k_fs_write(path,data) save(path,data,false)
#define k_fs_create(path,data) save(path,data,true)
#endif

#ifdef KG_CLOCK
#ifndef _WIN32
#include <time.h>
#elif !defined(KG_FILES) && !defined(KG_TRACE)
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#endif
static V k_clock(void) {
    int64_t milliseconds=0;
#ifdef KG_TRACE
    if (replaying) {
        Buffer b=read_event("clock");
        if (!b.n) mismatch("missing timestamp");
        for (size_t i=0; i<b.n; ++i) {
            int digit=b.p[i]-'0';
            if (digit<0 || digit>9 || milliseconds>(INT64_MAX-digit)/10)
                mismatch("invalid timestamp");
            milliseconds=milliseconds*10+digit;
        }
        free(b.p);
        completed_event();
        return integer(milliseconds);
    }
#endif
    {
#ifdef _WIN32
        FILETIME now;
        GetSystemTimeAsFileTime(&now);
        uint64_t ticks=((uint64_t)now.dwHighDateTime<<32)|now.dwLowDateTime;
        milliseconds=(int64_t)(ticks/10000)-INT64_C(11644473600000);
#else
        struct timespec now;
        if (clock_gettime(CLOCK_REALTIME,&now)) die("cannot read clock");
        milliseconds=(int64_t)now.tv_sec*1000+now.tv_nsec/1000000;
#endif
        if (milliseconds<0) die("clock precedes the Unix epoch");
#ifdef KG_TRACE
        if (trace_file) {
            char buf[32];
            int n=snprintf(buf,sizeof buf,"%" PRId64,milliseconds);
            write_event("clock",buf,(size_t)n);
        }
#endif
    }
    return integer(milliseconds);
}
#endif
