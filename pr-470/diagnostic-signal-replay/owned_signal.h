#ifndef OWNED_SIGNAL_H
#define OWNED_SIGNAL_H
/* Fixed little-endian host ABI, no names, addresses or raw signal info. */
struct marker {
    __u64 cookie;
    __u32 role, tid, tgid, reserved;
};
struct observed {
    __u64 cookie, mono_ns;
    __u32 role, target_tid, target_tgid, phase, sig;
    __u32 context_tid, context_tgid, context_uid;
    __s32 group, result;
};
struct counts { __u64 matched, lost; };
_Static_assert(sizeof(struct marker) == 24, "marker ABI");
_Static_assert(sizeof(struct observed) == 56, "observed ABI");
_Static_assert(sizeof(struct counts) == 16, "count ABI");
#endif
