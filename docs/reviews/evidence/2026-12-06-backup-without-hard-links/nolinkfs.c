/* Passthrough FUSE filesystem that refuses link(2) with EPERM, as Linux vfat does. */
#define FUSE_USE_VERSION 31
#define _GNU_SOURCE
#include <fuse.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int base;
static const char *rel(const char *p) { return p[1] ? p + 1 : "."; }
#define CHK(x) ((x) == -1 ? -errno : 0)

static int nl_getattr(const char *p, struct stat *st, struct fuse_file_info *fi) {
    if (fi) return CHK(fstat(fi->fh, st));
    return CHK(fstatat(base, rel(p), st, AT_SYMLINK_NOFOLLOW));
}
static int nl_readlink(const char *p, char *buf, size_t n) {
    ssize_t r = readlinkat(base, rel(p), buf, n - 1);
    if (r == -1) return -errno;
    buf[r] = 0; return 0;
}
static int nl_mkdir(const char *p, mode_t m) { return CHK(mkdirat(base, rel(p), m)); }
static int nl_unlink(const char *p) { return CHK(unlinkat(base, rel(p), 0)); }
static int nl_rmdir(const char *p) { return CHK(unlinkat(base, rel(p), AT_REMOVEDIR)); }
static int nl_symlink(const char *t, const char *p) { return CHK(symlinkat(t, base, rel(p))); }
static int nl_rename(const char *a, const char *b, unsigned int flags) {
    return CHK(renameat2(base, rel(a), base, rel(b), flags));
}
static int nl_link(const char *a, const char *b) { (void)a; (void)b; return -EPERM; }
static int nl_chmod(const char *p, mode_t m, struct fuse_file_info *fi) {
    if (fi) return CHK(fchmod(fi->fh, m));
    return CHK(fchmodat(base, rel(p), m, 0));
}
static int nl_truncate(const char *p, off_t s, struct fuse_file_info *fi) {
    if (fi) return CHK(ftruncate(fi->fh, s));
    int fd = openat(base, rel(p), O_WRONLY);
    if (fd == -1) return -errno;
    int r = CHK(ftruncate(fd, s)); close(fd); return r;
}
static int nl_utimens(const char *p, const struct timespec tv[2], struct fuse_file_info *fi) {
    if (fi) return CHK(futimens(fi->fh, tv));
    return CHK(utimensat(base, rel(p), tv, AT_SYMLINK_NOFOLLOW));
}
static int nl_open(const char *p, struct fuse_file_info *fi) {
    int fd = openat(base, rel(p), fi->flags & ~O_NOFOLLOW);
    if (fd == -1) return -errno;
    fi->fh = fd; return 0;
}
static int nl_create(const char *p, mode_t m, struct fuse_file_info *fi) {
    int fd = openat(base, rel(p), fi->flags, m);
    if (fd == -1) return -errno;
    fi->fh = fd; return 0;
}
static int nl_read(const char *p, char *buf, size_t n, off_t off, struct fuse_file_info *fi) {
    (void)p; ssize_t r = pread(fi->fh, buf, n, off); return r == -1 ? -errno : (int)r;
}
static int nl_write(const char *p, const char *buf, size_t n, off_t off, struct fuse_file_info *fi) {
    (void)p; ssize_t r = pwrite(fi->fh, buf, n, off); return r == -1 ? -errno : (int)r;
}
static int nl_release(const char *p, struct fuse_file_info *fi) { (void)p; close(fi->fh); return 0; }
static int nl_fsync(const char *p, int d, struct fuse_file_info *fi) {
    (void)p; return CHK(d ? fdatasync(fi->fh) : fsync(fi->fh));
}
static int nl_opendir(const char *p, struct fuse_file_info *fi) {
    int fd = openat(base, rel(p), O_RDONLY | O_DIRECTORY);
    if (fd == -1) return -errno;
    DIR *d = fdopendir(fd);
    if (!d) { close(fd); return -errno; }
    fi->fh = (uint64_t)(uintptr_t)d; return 0;
}
static int nl_readdir(const char *p, void *buf, fuse_fill_dir_t fill, off_t off,
                      struct fuse_file_info *fi, enum fuse_readdir_flags fl) {
    (void)p; (void)off; (void)fl;
    DIR *d = (DIR *)(uintptr_t)fi->fh; struct dirent *e;
    rewinddir(d);
    while ((e = readdir(d))) fill(buf, e->d_name, NULL, 0, 0);
    return 0;
}
static int nl_releasedir(const char *p, struct fuse_file_info *fi) {
    (void)p; closedir((DIR *)(uintptr_t)fi->fh); return 0;
}
static int nl_fsyncdir(const char *p, int d, struct fuse_file_info *fi) {
    (void)p; (void)d; return CHK(fsync(dirfd((DIR *)(uintptr_t)fi->fh)));
}
static const struct fuse_operations ops = {
    .getattr = nl_getattr, .readlink = nl_readlink, .mkdir = nl_mkdir, .unlink = nl_unlink,
    .rmdir = nl_rmdir, .symlink = nl_symlink, .rename = nl_rename, .link = nl_link,
    .chmod = nl_chmod, .truncate = nl_truncate, .utimens = nl_utimens, .open = nl_open,
    .create = nl_create, .read = nl_read, .write = nl_write, .release = nl_release,
    .fsync = nl_fsync, .opendir = nl_opendir, .readdir = nl_readdir,
    .releasedir = nl_releasedir, .fsyncdir = nl_fsyncdir,
};
int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: nolinkfs BACKING MOUNTPOINT [fuse options]\n"); return 2; }
    base = open(argv[1], O_RDONLY | O_DIRECTORY);
    if (base == -1) { perror(argv[1]); return 1; }
    argv[1] = argv[0];
    umask(0);
    return fuse_main(argc - 1, argv + 1, &ops, NULL);
}
