# Generated-target retirement (opt-in, report-only prototype)

The GitHub repository is the durable source of truth. [Issue #406](https://github.com/TrainerX493/BDRPG/issues/406) authorizes this prototype, not live deletion. It complements [manual scratch/worktree cleanup](WORKTREE-CLEANUP.md); neither a process/session exit nor age is a handback.

## What this covers

- Private normal Cargo targets: root `target/`, `desktop/target/`, `desktop/target-iteration/` in registered worktrees, and explicitly dedicated targets under a `review-*` or `probe-*` scratch root. Existing build and verification commands create these; independent tests, probes and mutants also create fresh targets. A whole-scratch or worktree removal is the wrong granularity when the sibling source, build receipts, raw controls or exact executable must remain.
- Only registered target/profile outputs from a known producer. Active, unpublished, dirty, legacy/unregistered, moved, unknown, prior-refused, protected, baseline and unique-evidence items are retained. Do not scan or reclaim arbitrary project/user/scratch paths, Git refs/worktrees, session histories, toolchain, dependency cache or credentials. The owner elected to leave unpublished historical Git/T3 state locally as-is. #391 stays in Claude's lane until separately released.
- Recoverability ratings 1–4 are candidates once proved regenerable or durably recovered; 5–6 retain necessary compact, sanitized project evidence on GitHub (or a separately approved private archive); ratings 7–10/unknown retain until individually verified. A short-lived Actions artifact is not a durable archive if it is the sole copy of necessary evidence. Record material differences, unique failures, uncertainties and exact provenance, not redundant images or gigabytes of regenerated binaries. Preserve current latest native baseline and any still-needed historical executable.

## Routine trigger

Disabled by default. A manager opts a newly created dedicated target into the registry at the start of the build/review, records the normal Cargo-created identity and producer receipt, then explicitly hands it back when the report and necessary durable GitHub evidence are preserved. Claim again **before** reusing it. The lease never expires on agent/process exit. Run handback/report from the managing checkout outside the producer worktree, once its lease is explicitly returned and relevant processes are idle. An open, reopened or moved PR, changed source, active lease/known relevant process, uncertain proof, missing marker or unexpected target yields HOLD. Forty-eight hours is a review signal, not permission.

For example, after creating the dedicated private parent directory, but before Cargo creates the target (replace illustrative worktree, PR, IDs and hashes; no hook):

```sh
tools/generated-cleanup.py register --worktree worktrees/review-i123 \
  --target review-i123-types/types-target --manifest desktop/Cargo.toml \
  --profile dev --role build --pr 456
# Run the normal guarded pinned all-target type checks in that new private target.
# After saving real receipts:
tools/generated-cleanup.py seal ID --producer-sha PRODUCER_SHA256
tools/generated-cleanup.py receipt ID --recoverability 3 \
  --recipe "Pinned Rust, locked offline all-target type check" \
  --file pr-456/producer.json PRODUCER_SHA256 > handback-receipt.json
# Publish the sanitized producer evidence and proposal together to the evidence branch.
tools/generated-cleanup.py handback ID --ref z-stack-evidence \
  --pin EVIDENCE_COMMIT --path pr-456/handback-receipt.json --sha256 RECEIPT_SHA256
tools/generated-cleanup.py report --id ID
```

The compact producer JSON must have schema `bdrpg-generated-producer-v1`, the returned registration `id`, `epoch`, exact `source_head` / `source_tree`, Rust `pin`, `manifest`, `profile`, actual short sanitized `command`, `exit: 0` and `finished_at` (epoch seconds, within the registered/sealed build interval). This is a manager-attested record of execution, not evidence that this prototype ran Cargo. Hash those exact bytes for `seal --producer-sha` and include that file among the named pinned evidence. Preserve the real build/test/guard and material proof separately as necessary; a typed receipt cannot decide whether evidence is sufficient without independent review.

The pinned receipt binds the target registration, lease generation, exact source/PR and named material evidence hashes; an opaque target commitment also binds the exact private paths, identities and seal without publishing them. The report rechecks the live protected ref and fetched bytes, live PR/source and target, not a boolean “published” flag. It does not fetch or update local Git refs: missing commit objects or unavailable GitHub checks HOLD. `ELIGIBLE` includes a machine-readable `dry_run_argv`, `proposed_clean_argv`, record and plan digests. `HOLD` has a reason and no removal plan; an exact unregistered lookup (`report --target <relative-target>`) is HOLD_UNKNOWN without inspecting the target. `claim ID` reactivates the durable lease before reuse (on an already handed-back target the prior seal must still match); `hold ID --reason prior-refusal` permanently protects a refusal. A baseline is registered with `--role baseline --baseline-group GROUP`; the newest verified group member is retained, and all historical baselines/needed executables are held in this first prototype. No automatic reclassification.

The draft is report-only: it cannot run Cargo clean, remove a target or start a hook. A positive report is a snapshot, not authorization for future removal. The manager must recheck the exact target, evidence, refs, lease and supported verbose dry run before a separately approved single-target clean. Keep the original registered identity and receipts. If Cargo refuses, preserve a refusal hold; never create a marker or use alternate removal. A future automatic activation needs owner review of exact one-target apply scope, the same fresh checks under an exclusive lease, explicit opt-in/disable behavior and the normal one-Cargo 6GiB/no swap slot. No recurring destructive action is enabled by this draft. Disable it simply by not invoking the manager commands; do not delete the registry to clear protection.

Save the JSON report before and, after a later independently authorized single-target action, save a fresh report (`report --id ID`) again; both record actual available space (statfs and conservative Btrfs estimate if available). Logical or reflink byte totals are not promised reclaim. The receipt must identify the exact command, profile, scope, target identity, exit and protected evidence. If an output is already absent, report that without claiming it was removed by this tool.

## Verification

Run `python3 -IB tests/generated-cleanup.py` in a clean review checkout. It uses disposable filesystem/Git fixtures and injected GitHub/space observations; the direct CLI disabled/help paths use an isolated HOME. No live Cargo, systemd, GitHub cleanup, registry or production target is exercised, and the prototype does not alter CI. Actual installation/activation and supported guarded dry-run path review remain a separate owner-approved step.
