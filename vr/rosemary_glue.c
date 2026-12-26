extern void *rosemary_host_dlopen(const char *, int) __attribute__((weak_import));
extern void *rosemary_host_dlsym(void *, const char *) __attribute__((weak_import));

typedef struct {
    void *(*open)(const char *, int);
    int (*close)(void *);
    void *(*symbol)(void *, const char *);
} HostLibraries;

static void *open_library(const char *library, int mode) {
    return rosemary_host_dlopen ? rosemary_host_dlopen(library, mode) : 0;
}

static int keep_library_open(void *library) {
    (void)library;
    return 0;
}

static void *find_symbol(void *library, const char *name) {
    return rosemary_host_dlsym ? rosemary_host_dlsym(library, name) : 0;
}

static HostLibraries host_libraries = {open_library, keep_library_open, find_symbol};

HostLibraries *_elfcalls = &host_libraries;
