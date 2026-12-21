/* File effects are opt-in. Validate each relative component, reject links and
 * stage replacements in the same directory as the destination. Grants are
 * intended for directories controlled by the user running the program. */
#define FILE_LIMIT 1048576
enum PathType { KG_INVALID_PATH, KG_ABSENT, KG_REGULAR, KG_DIRECTORY };
static const char *read_root, *write_root;

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <shellapi.h>
static wchar_t *wide_path(const char *s) {
    int n=MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,s,-1,NULL,0);
    if (!n) die("invalid file path");
    wchar_t *w=reserve(NULL,(size_t)n*sizeof(wchar_t));
    MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,s,-1,w,n);
    return w;
}
static enum PathType path_type(const char *s) {
    wchar_t *w=wide_path(s);
    DWORD attr=GetFileAttributesW(w);
    DWORD error=GetLastError();
    free(w);
    if (attr==INVALID_FILE_ATTRIBUTES) return error==ERROR_FILE_NOT_FOUND ? KG_ABSENT : KG_INVALID_PATH;
    if (attr & (FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DEVICE)) return KG_INVALID_PATH;
    return attr & FILE_ATTRIBUTE_DIRECTORY ? KG_DIRECTORY : KG_REGULAR;
}
static FILE *open_file(const char *s,bool create) {
    wchar_t *w=wide_path(s);
    HANDLE h=CreateFileW(w,create?GENERIC_WRITE:GENERIC_READ,FILE_SHARE_READ,NULL,
                         create?CREATE_NEW:OPEN_EXISTING, FILE_FLAG_OPEN_REPARSE_POINT,NULL);
    free(w);
    if (h==INVALID_HANDLE_VALUE) return NULL;
    int fd=_open_osfhandle((intptr_t)h,_O_BINARY|(create?_O_WRONLY:_O_RDONLY));
    if (fd<0) { CloseHandle(h); return NULL; }
    FILE *file=_fdopen(fd,create?"wb":"rb");
    if (!file) _close(fd);
    return file;
}
static bool replace_file(const char *from,const char *to) {
    wchar_t *a=wide_path(from), *b=wide_path(to);
    bool success=MoveFileExW(a,b,MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH);
    free(a);
    free(b);
    return success;
}
static void discard_file(const char *s) {
    wchar_t *w=wide_path(s);
    DeleteFileW(w);
    free(w);
}
static bool sync_file(FILE *f) { return !_commit(_fileno(f)); }
static unsigned long process_id(void) { return GetCurrentProcessId(); }
static bool device_name(const char *s, size_t n) {
    size_t base=0;
    while (base<n && s[base]!='.') base++;
    while (base && s[base-1]==' ') base--;
    if (base>7) return false;
    char name[8]={0};
    for (size_t i=0; i<base; i++) name[i]=s[i]>='a' && s[i]<='z'? s[i]-32 : s[i];
    return !strcmp(name,"CON") || !strcmp(name,"NUL") || !strcmp(name,"PRN") ||
           !strcmp(name,"AUX") || !strcmp(name,"CONIN$") || !strcmp(name,"CONOUT$") ||
           ((!strncmp(name,"COM",3) || !strncmp(name,"LPT",3)) &&
           ((base==4 && name[3]>='0' && name[3]<='9') ||
            (base==5 && (unsigned char)name[3]==194 && strchr("\xb9\xb2\xb3",name[4]))));
}
#else
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>
static enum PathType path_type(const char *s) {
    struct stat info;
    if (lstat(s,&info)<0) return errno==ENOENT ? KG_ABSENT : KG_INVALID_PATH;
    if (S_ISREG(info.st_mode)) return KG_REGULAR;
    if (S_ISDIR(info.st_mode)) return KG_DIRECTORY;
    return KG_INVALID_PATH;
}
static FILE *open_file(const char *s,bool create) {
    int fd=open(s, O_NOFOLLOW|(create? O_WRONLY|O_CREAT|O_EXCL : O_RDONLY),0600);
    if (fd<0) return NULL;
    FILE *file=fdopen(fd,create?"wb":"rb");
    if (!file) close(fd);
    return file;
}
static bool replace_file(const char *from,const char *to) { return !rename(from,to); }
static void discard_file(const char *s) { unlink(s); }
static bool sync_file(FILE *f) { return !fsync(fileno(f)); }
static unsigned long process_id(void) { return (unsigned long)getpid(); }
#endif

#ifdef _WIN32
static void free_grants(void) { free((void *)read_root); free((void *)write_root); }
#endif
static bool replaying;
#ifdef KG_TRACE
static bool replay_step;
static size_t replay_until;
static size_t parse_until(const char *s) {
    size_t value=0;
    for (; *s; ++s) {
        size_t digit=(size_t)(*s-'0');
        if (digit>9 || value>(SIZE_MAX-digit)/10) die("invalid --until event number");
        value=value*10+digit;
    }
    if (!value) die("expected a positive event number for --until");
    return value;
}
#endif
static bool active_recording(const char *path) {
    if (!trace_file || replaying) return false;
#ifdef _WIN32
    BY_HANDLE_FILE_INFORMATION a,b;
    wchar_t *w=wide_path(path);
    HANDLE h=CreateFileW(w,0,FILE_SHARE_READ|FILE_SHARE_WRITE,NULL,OPEN_EXISTING,FILE_FLAG_OPEN_REPARSE_POINT,NULL);
    free(w);
    if (h==INVALID_HANDLE_VALUE) return true;
    bool match=!GetFileInformationByHandle(h,&a) ||
        !GetFileInformationByHandle((HANDLE)_get_osfhandle(_fileno(trace_file)),&b) ||
        (a.dwVolumeSerialNumber==b.dwVolumeSerialNumber && a.nFileIndexHigh==b.nFileIndexHigh &&
         a.nFileIndexLow==b.nFileIndexLow);
    CloseHandle(h);
    return match;
#else
    struct stat a,b;
    return stat(path,&a) || fstat(fileno(trace_file),&b) ||
        (a.st_dev==b.st_dev && a.st_ino==b.st_ino);
#endif
}
static __attribute__((cold,noinline)) void startup(int argc, char **argv) {
    init_io();
#ifdef _WIN32
    /* The CRT's narrow argv can lose characters in a grant directory. */
    wchar_t **args=CommandLineToArgvW(GetCommandLineW(),&argc);
    if (!args) die("cannot read arguments");
    argv=reserve(NULL,(size_t)argc*sizeof(char *));
    for (int i=1; i<argc; i++) {
        int n=WideCharToMultiByte(CP_UTF8,0,args[i],-1,NULL,0,NULL,NULL);
        if (!n) die("invalid grant directory");
        argv[i]=reserve(NULL,n);
        WideCharToMultiByte(CP_UTF8,0,args[i],-1,argv[i],n,NULL,NULL);
    }
    LocalFree(args);
#endif
#ifdef KG_TRACE
    const char *trace_path=NULL;
#endif
    for (int i=1; i<argc;) {
        char *flag=argv[i++];
#ifdef KG_TRACE
        if (!strcmp(flag,"--step") && !replay_step) {
            replay_step=true;
#ifdef _WIN32
            free(flag);
#endif
            continue;
        }
#endif
        if (i>=argc) die("expected option value");
        char *value=argv[i++];
#ifdef KG_TRACE
        if (!strcmp(flag,"--until") && !replay_until) {
            replay_until=parse_until(value);
#ifdef _WIN32
            free(flag);
            free(value);
#endif
            continue;
        }
#endif
        if (!strcmp(flag,"--record") || !strcmp(flag,"--replay")) {
#ifndef KG_TRACE
            die("rebuild with --with-replay to record or replay");
#else
            if (trace_path) die("duplicate trace option");
            replaying=!strcmp(flag,"--replay");
            trace_path=value;
#endif
        } else {
            if (path_type(value)!=KG_DIRECTORY) die("expected a grant directory");
            if (!strcmp(flag,"--allow-read") && !read_root) read_root=value;
            else if (!strcmp(flag,"--allow-write") && !write_root) write_root=value;
            else die("expected --allow-read DIR or --allow-write DIR once each");
        }
#ifdef _WIN32
        free(flag);
#endif
    }
#ifdef _WIN32
    free(argv);
    atexit(free_grants);
#endif
#ifdef KG_TRACE
    if ((replay_step || replay_until) && !replaying) die("--step and --until require --replay");
    if (replaying && (read_root || write_root)) die("replay takes no grants");
    if (trace_path) {
        if (replaying && path_type(trace_path)!=KG_REGULAR) die("expected regular trace");
        trace_file=open_file(trace_path,!replaying);
        if (!trace_file) die("cannot open trace");
#ifdef _WIN32
        free((void *)trace_path);
#endif
        if (replaying) {
            const char *header="krygo-trace 1";
            while (*header) if (fgetc(trace_file)!=*header++) die("invalid trace header");
            int c=fgetc(trace_file);
            if (c=='\r') c=fgetc(trace_file);
            if (c!='\n') die("invalid trace header");
        } else if (fputs("krygo-trace 1\n",trace_file)==EOF) die("trace write failed");
    }
#endif
}
static bool segment(const char *s,size_t n) {
    if (!n || s[n-1]=='.' || s[n-1]==' ') return false;
#ifdef _WIN32
    if (device_name(s,n)) return false;
#endif
    for (size_t i=0; i<n;) {
        int c=decode(s,n,&i);
        if (c<32 || (c>=127 && c<=159) || c==':' || c=='\\') return false;
    }
    return true;
}
static const char *resolve_path(V name,bool write,char **out,bool *present) {
    const char *root=write ? write_root : read_root;
    if (!root) return write ? "FileWrite denied: pass --allow-write DIR" : "FileRead denied: pass --allow-read DIR";
    size_t len=strlen(root);
    char *path=reserve(NULL,plus(plus(len,byte_length(name)),2));
    memcpy(path,root,len);
    const char *s=bytes(name);
    size_t start=0;
    for (size_t i=0; i<=byte_length(name); i++) {
        if (i<byte_length(name) && s[i]!='/') continue;
        if (!segment(s+start,i-start)) {
            free(path);
            return "expected a relative file path without traversal";
        }
        path[len++]='/';
        memcpy(path+len,s+start,i-start);
        len+=i-start;
        path[len]=0;
        start=i+1;
        enum PathType type=path_type(path);
        if (i==byte_length(name) && (type==KG_REGULAR || type==KG_ABSENT)) {
            if (type==KG_REGULAR && active_recording(path)) {
                free(path);
                return "file is outside the grant or is the active recording";
            }
            *present=type==KG_REGULAR;
            *out=path;
            return NULL;
        }
        if (type!=KG_DIRECTORY || i==byte_length(name)) {
            free(path);
            return "expected a regular file without links";
        }
    }
    free(path);
    return "invalid path";
}
static V live_exists(V name) {
    char *path;
    bool present;
    const char *error=resolve_path(name,false,&path,&present);
    if (error) return err(error);
    free(path);
    return ok(k_bool(present));
}
static V live_read(V name) {
    char *path;
    bool present;
    const char *error=resolve_path(name,false,&path,&present);
    if (error) return err(error);
    FILE *file=present ? open_file(path,false) : NULL;
    free(path);
    if (!file) return err("could not open file");
    char *data=reserve(NULL,FILE_LIMIT+1);
    size_t n=fread(data,1,FILE_LIMIT+1,file);
    if (ferror(file)) error="could not read file";
    else if (n>FILE_LIMIT) error="file exceeds 1 MiB";
    else if (!utf8(data,n)) error="expected UTF-8 file";
    fclose(file);
    V result=error ? err(error) : ok(text(data,n));
    free(data);
    return result;
}
static V save(V name,V data,bool exclusive) {
    if (byte_length(data)>FILE_LIMIT) return err("file exceeds 1 MiB");
    char *path;
    bool present;
    const char *error=resolve_path(name,true,&path,&present);
    if (error) return err(error);
    if (present && exclusive) { free(path); return err("file already exists"); }
    char *stage=path;
    if (!exclusive) {
        static unsigned long counter;
        size_t prefix=(size_t)(strrchr(path,'/')-path)+1;
        stage=reserve(NULL,plus(prefix,80));
        memcpy(stage,path,prefix);
        snprintf(stage+prefix,80,".krygo-%lu-%lu.tmp",process_id(),++counter);
    }
    FILE *file=open_file(stage,true);
    if (!file) error="could not create file";
    else {
        bool done=fwrite(bytes(data),1,byte_length(data),file)==byte_length(data) && !fflush(file) && sync_file(file);
        if (fclose(file)) done=false;
        if (!done || (!exclusive && !replace_file(stage,path))) {
            discard_file(stage);
            error="could not save file";
        }
    }
    if (!exclusive) free(stage);
    free(path);
    return error ? err(error) : ok(integer((int64_t)byte_length(data)));
}
