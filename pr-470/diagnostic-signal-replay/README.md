# Historical native termination diagnostic — 2027-01-02

This is a separate diagnostic replay of the previously reviewed #470 candidate, not a new product review, merge gate, benchmark, or replacement for any earlier evidence.

## Why investigate

Several normal native verification arms stopped unexpectedly with exit 143. The earlier interrupted arms remain uncredited; signal origin and cause remain unknown. They were not evidence of a product defect, an OOM, or a verified guard/permission failure. The public records distinguish genuinely interrupted work from separate driver/OCR/focus mistakes:

- [#466 interrupted review](https://github.com/TrainerX493/BDRPG/pull/466#issuecomment-8291476336) and [later complete review](https://github.com/TrainerX493/BDRPG/pull/466#issuecomment-8296108586); [pinned interrupted receipts](https://github.com/TrainerX493/BDRPG/tree/4d15066acede1641a088f379e3468e98a2e54ddb/pr-466).
- [#468 completed review with separately uncredited interruption](https://github.com/TrainerX493/BDRPG/pull/468#issuecomment-8298739230); [pinned receipts](https://github.com/TrainerX493/BDRPG/tree/7d1d0bb28e43c5dc8ab77e36b38ce61880b935a8/pr-468/current).
- [#470 completed review and two historical exit-143 interruptions](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8301022179); [pinned original evidence](https://github.com/TrainerX493/BDRPG/tree/baa109bcd2863e437c93d1baf8387229f6689cb4/pr-470/current). The later originally interrupted candidate arm stopped after packet 16, while awaiting the required terminal no-input packet 17. Its signal origin was unknown.

## Observer validation

Three separately approved, bounded, harmless checks established the local measurement capability before the replay:

1. A temporary isolated tracefs instance captured one known caught SIGTERM generation and delivery, with zero loss and independently verified cleanup. A prior strict default-fatal witness had failed its exact event-count assertion; its actual count is unknown. Linux can represent a default-fatal group exit differently from the original generated signal; this is a plausible explanation, not an attribution of that failure.
2. A transient exact-task eBPF observer (the two-hook source and ABI are included) was compiled once using installed clang/libbpf, loaded and attached on the actual kernel. One exact own child was admitted by **pidfd-keyed task-local BPF storage**; an unregistered own sibling handled the same SIGTERM with zero recorded events. The admitted child produced the two expected records, with zero loss; both exited 42. All unpinned handles and markers were disposed of.
3. A separately supervised ordinary strace tracee was admitted by an authenticated private Unix peer connection and kernel peerpidfd before exec. The same task birth and storage marker were verified after its fixed exec; known caught TERM generated and delivered as expected, zero loss, ordinary exit 42, observer cleanup verified. This establishes the controlled bridge, not all possible production or group-signal paths.

Numeric PID-only ftrace filters were not used for the real replay: retained pidfds do not reserve reaped numeric PIDs, and a conditional exit-trigger is not an absolute lifetime boundary.

## One actual replay

Same exact retained trial `ccb7d91c3f0ee3a81c94c5ee85913decf72bcfcc`, candidate binary and synthetic fixture; integrated master `a5c858374685a2a0af25e00134da2c53ac26f459` differs only in two review Markdown files. No build or product change. One historical candidate 1366×768 at scale 1.5 arm, normal guarded native workflow, unchanged steps/limits and proper integer stage 17 no-input terminal request before terminal polling. Both actual leader tasks were individually admitted and verified after the ordinary exec under their existing strace wrappers; a separate bounded administrator observer kept the exact task-identity capture alive until their exits.

- Genuine native PASS: 17 requests and ACKs, 17 distinct screenshots and 18 model/image rows; each screenshot byte-identical to the previously independently verified candidate at this configuration; exact read-only saved fixture unchanged. No repeat image bundle is included.
- Both ordinary traces recorded exit 0 only. The independent observer observed both admitted leader exits, **0 matching signal records and 0 ring losses**, with verified unpinned cleanup. Coverage from admission to exit: wrapper 96.383 s; helper 94.455 s.
- 95 telemetry samples over 94.061 s; scope memory peak 508,071,936 B (~484.5 MiB), max interval CPU 1.194 cores, host available memory minimum ~21.75 GiB, max sampled aggregate busy CPU 23.58%. Scope memory limit/OOM/swap/throttle and memory PSI indicators were zero; sampled host memory PSI averages were zero and cumulative counters did not increase. The kernel aggregate journal query was unavailable (exit 1), not proof of an empty kernel journal.
- There was no observed recurrence or sampled evidence of exhaustion in this one replay. No historical sender or failure cause has been identified.

The exact-task observer is limited to SIGTERM/SIGKILL/SIGINT/SIGHUP generation and delivery associated with the two admitted **leader tasks**. Other signals, threads, actors, moments before admission, and observer/system-wide loss are not covered. Kernel generation context is not automatically the authenticated external sender. A normal exit does not prove future absence or earlier causation, and an instrumented replay is not timing-equivalent to the original.

See [receipt summary](receipt-summary.json) and [future necessary-run procedure](observer-procedure.md).
