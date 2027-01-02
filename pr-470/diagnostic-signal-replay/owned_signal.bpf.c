/* One temporary harmless-owned-task signal witness. No process names,
 * argv, address/stack output, process enumeration, kernel writes or
 * creation of task markers by BPF. Actual attachment requires review. */
#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_core_read.h>
#include <bpf/bpf_tracing.h>
#include "owned_signal.h"

struct task_struct { int pid; int tgid; } __attribute__((preserve_access_index));
struct kernel_siginfo;
struct k_sigaction;

struct {
    __uint(type, BPF_MAP_TYPE_TASK_STORAGE);
    __uint(map_flags, BPF_F_NO_PREALLOC);
    __type(key, int);
    __type(value, struct marker);
} admitted SEC(".maps");

struct {
    __uint(type, BPF_MAP_TYPE_RINGBUF);
    __uint(max_entries, 65536);
} events SEC(".maps");

struct {
    __uint(type, BPF_MAP_TYPE_ARRAY);
    __uint(max_entries, 1);
    __type(key, __u32);
    __type(value, struct counts);
} stats SEC(".maps");

static __always_inline int emit(struct task_struct *target, int sig,
                                int phase, int group, int result)
{
    if (!target || (sig != 15 && sig != 9 && sig != 2 && sig != 1))
        return 0;
    /* Identity on the actual target task object. NOT a numeric PID map.
     * Unmarked targets return before any context fields or records.
     * Flags 0: lookup only, never create local storage. */
    const struct marker *m = bpf_task_storage_get(&admitted, target, 0, 0);
    if (!m || m->cookie == 0 || m->role != 1 || m->reserved != 0)
        return 0;
    __u32 tid = BPF_CORE_READ(target, pid);
    __u32 tgid = BPF_CORE_READ(target, tgid);
    if (!tid || tid != m->tid || tgid != m->tgid || tid != tgid)
        return 0;
    __u32 key = 0;
    struct counts *c = bpf_map_lookup_elem(&stats, &key);
    if (!c)
        return 0;
    __sync_fetch_and_add(&c->matched, 1);
    struct observed *rec = bpf_ringbuf_reserve(&events, sizeof(*rec), 0);
    if (!rec) {
        __sync_fetch_and_add(&c->lost, 1);
        return 0;
    }
    /* Current execution context is not an authenticated external sender.
     * No dereference of potentially sentinel kernel_siginfo pointers. */
    __u64 context = bpf_get_current_pid_tgid();
    rec->cookie = m->cookie;
    rec->mono_ns = bpf_ktime_get_ns();
    rec->role = m->role;
    rec->target_tid = tid;
    rec->target_tgid = tgid;
    rec->phase = phase;
    rec->sig = sig;
    rec->context_tid = (__u32)context;
    rec->context_tgid = (__u32)(context >> 32);
    rec->context_uid = (__u32)bpf_get_current_uid_gid();
    rec->group = group;
    rec->result = result;
    bpf_ringbuf_submit(rec, 0);
    return 0;
}

SEC("tp_btf/signal_generate")
int BPF_PROG(owned_generate, int sig, struct kernel_siginfo *info,
             struct task_struct *task, int group, int result)
{
    (void)ctx;
    (void)info;
    return emit(task, sig, 1, group, result);
}

SEC("tp_btf/signal_deliver")
int BPF_PROG(owned_deliver, int sig, struct kernel_siginfo *info,
             struct k_sigaction *action)
{
    (void)ctx;
    (void)info;
    (void)action;
    if (sig != 15 && sig != 9 && sig != 2 && sig != 1)
        return 0;
    return emit(bpf_get_current_task_btf(), sig, 2, -1, -1);
}

char LICENSE[] SEC("license") = "GPL";
