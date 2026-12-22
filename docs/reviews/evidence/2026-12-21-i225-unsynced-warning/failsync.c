/* Fail fsync and fdatasync with EIO on the directories listed in FAILSYNC_DIRS (absolute
   paths joined by ':'), so a save's final directory sync is unconfirmed. Every other sync
   still runs. For native evidence on #225 only. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int listed(int fd) {
    struct stat st;
    const char *dirs = getenv("FAILSYNC_DIRS");
    if (!dirs || fstat(fd, &st) != 0 || !S_ISDIR(st.st_mode)) return 0;
    char link[64], path[PATH_MAX];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, sizeof path - 1);
    if (n < 0) return 0;
    path[n] = 0;
    size_t len = strlen(path);
    for (const char *p = dirs; *p;) {
        const char *end = strchr(p, ':');
        size_t m = end ? (size_t)(end - p) : strlen(p);
        if (m == len && strncmp(p, path, m) == 0) return 1;
        if (!end) break;
        p = end + 1;
    }
    return 0;
}

int fsync(int fd) {
    static int (*real)(int);
    if (!real) real = dlsym(RTLD_NEXT, "fsync");
    if (listed(fd)) { errno = EIO; return -1; }
    return real(fd);
}

int fdatasync(int fd) {
    static int (*real)(int);
    if (!real) real = dlsym(RTLD_NEXT, "fdatasync");
    if (listed(fd)) { errno = EIO; return -1; }
    return real(fd);
}
