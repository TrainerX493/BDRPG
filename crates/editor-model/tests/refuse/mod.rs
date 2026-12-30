//! Has the system refuse what a save asks for, so that the code needs no hook for it (#163).
use std::io;

/// From now on the system refuses all of these `calls` in this thread, with `error`.
pub fn refuse(calls: &[libc::c_long], error: i32) {
    let [load, jump, answer] = [
        libc::BPF_LD | libc::BPF_W | libc::BPF_ABS,
        libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K,
        libc::BPF_RET | libc::BPF_K,
    ]
    .map(|code| code as u16);
    // SAFETY: these only make a filter. It holds for this thread alone, and the kernel copies it
    // before `prctl` returns.
    unsafe {
        // The first thing that a filter is given is the number of the call.
        let mut filter = vec![libc::BPF_STMT(load, 0)];
        for &call in calls {
            filter.push(libc::BPF_JUMP(jump, call as u32, 0, 1));
            filter.push(libc::BPF_STMT(
                answer,
                libc::SECCOMP_RET_ERRNO | error as u32,
            ));
        }
        filter.push(libc::BPF_STMT(answer, libc::SECCOMP_RET_ALLOW));
        let filter = libc::sock_fprog {
            len: filter.len() as u16,
            filter: filter.as_mut_ptr(),
        };
        // `prctl` reads every number after the first as this type.
        let [no, yes, by_filter]: [libc::c_ulong; 3] = [0, 1, libc::SECCOMP_MODE_FILTER.into()];
        // Without this, only root may set a filter.
        let set = libc::prctl(libc::PR_SET_NO_NEW_PRIVS, yes, no, no, no);
        assert_eq!(set, 0, "{}", io::Error::last_os_error());
        let set = libc::prctl(libc::PR_SET_SECCOMP, by_filter, &filter);
        assert_eq!(set, 0, "{}", io::Error::last_os_error());
    }
}
