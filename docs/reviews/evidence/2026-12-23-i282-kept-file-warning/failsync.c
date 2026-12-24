/* Leave one save's final folder sync unconfirmed: fsync and fdatasync fail with EIO on the folder
   FAILSYNC_DIR once its project.json is no longer the 13-byte damaged file that steps.py wrote.
   The kept copy is published before that, so its own sync still runs. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <sys/stat.h>

static int refuse(int fd) {
    struct stat folder, target, manifest;
    const char *dir = getenv("FAILSYNC_DIR");
    return dir && !fstat(fd, &folder) && !stat(dir, &target) && folder.st_dev == target.st_dev &&
           folder.st_ino == target.st_ino && !fstatat(fd, "project.json", &manifest, 0) && manifest.st_size != 13;
}

int fsync(int fd) {
    if (refuse(fd)) return errno = EIO, -1;
    return ((int (*)(int))dlsym(RTLD_NEXT, "fsync"))(fd);
}

int fdatasync(int fd) {
    if (refuse(fd)) return errno = EIO, -1;
    return ((int (*)(int))dlsym(RTLD_NEXT, "fdatasync"))(fd);
}
