# Generated-target retirement (report-only by default; guarded apply draft)

The GitHub repository is the durable source of truth. [Issue #406](https://github.com/TrainerX493/BDRPG/issues/406) delivered the verified report-only foundation; [#410](https://github.com/TrainerX493/BDRPG/issues/410) adds the guarded execution-stage draft, not production activation. It complements [manual scratch/worktree cleanup](WORKTREE-CLEANUP.md); neither a process/session exit nor age is a handback.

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

Production CLI apply is disabled before any registry/probe. A positive report is a snapshot, not authority. The guarded draft interface is `apply ID --plan-sha256 EXACT_FRESH_PLAN --confirm` (available only to the injected new synthetic fixture backend in this draft). It recomputes the command and exact plan; it does not execute JSON argv. A private persisted attempt and exclusive registry lock protect the cooperative lease, actual normal verbose dry-run must exactly list the selected target/profile paths, then live identity/source/ref/evidence/lease/process/free guards are rechecked immediately before normal Cargo. Intent is durable before launch; any refusal, interrupted/uncertain action or unexpected postcondition remains held, with no retry or alternate removal. Success records selected absence, protected sibling/source, exit and observed free space; repeat is receipt-only. Never fabricate a marker or clear a refusal.

The normal Cargo path still resolves names after launch. An exclusive cooperative lock and immediate FD/identity checks do not defeat a hostile or uninstrumented process renaming paths or using a target concurrently. Require quiescence, claim before reuse, and fail closed on detectable changes. No production apply, hook or recurring destructive action is enabled by this draft; any live activation needs separate owner review of the exact scope and residual limits. Do not delete the registry to clear protections.

The attempt receipt records actual available space before and after an independently authorized single-target action (statfs and conservative Btrfs estimate if available). Logical or reflink byte totals are not promised reclaim. The receipt must identify the exact command, profile, scope, target identity, exit and protected evidence. If an output is already absent, report that without claiming it was removed by this tool.

## Verification

Run `python3 -IB tests/generated-cleanup.py` in a clean review checkout. It uses disposable filesystem/Git fixtures and injected GitHub/space observations; the direct CLI disabled/help paths use an isolated HOME. The unit fixture suite exercises no real Cargo, systemd, GitHub/production registry or production targets; the draft does not alter CI. Actual installation/activation and supported guarded dry-run path review remain a separate owner-approved step.

The explicit independent real-command witness uses `python3 -IB tests/generated-cleanup-cargo-fixture.py --run-new-synthetic-fixture --approved-processes PRIVATE_REVIEWED_FILE --sha256 EXACT_SHA`. The first attempted witness held before Cargo on its process check; a later read-only audit found inaccessible metadata on same-UID manager/desktop helpers (the original exact reason was not captured). A fresh synthetic witness alone may carry a privately reviewed exact PID/start-time/UID/cgroup/unit proof, bound into its plan; production default remains fail-closed. Live systemd unit identity must still match. Always hold unknown/changed identities, known compiler/editor processes, and any readable relevant cwd/executable, even for a listed process. Proof file/hash is explicit, never a generic process or scope allowlist; keep actual identities private. It always makes a new private scratch, local synthetic Git source/evidence and tiny dependency-free Cargo crate, uses real pinned guarded builds for normal marker creation and cleans only its dev profile (protect release and source). No existing target, live GitHub/registry or owner desktop. Mocked PR/protected-ref transport is explicitly synthetic; filesystem/Cargo/space/command receipts are actual. Retain the private fixture evidence for review.
