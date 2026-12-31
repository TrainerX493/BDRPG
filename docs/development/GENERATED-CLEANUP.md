# Generated-target retirement (report-only by default; guarded apply draft)

The GitHub repository is the durable source of truth. [Issue #406](https://github.com/TrainerX493/BDRPG/issues/406) delivered the verified report-only foundation; [#410](https://github.com/TrainerX493/BDRPG/issues/410) adds the guarded execution-stage draft, not production activation. It complements [manual scratch/worktree cleanup](WORKTREE-CLEANUP.md); neither a process/session exit nor age is a handback.

## What the report-only registry covers

- Private normal Cargo targets: root `target/`, `desktop/target/`, `desktop/target-iteration/` in registered worktrees, and explicitly dedicated targets under a `review-*` or `probe-*` scratch root. Existing build and verification commands create these; independent tests, probes and mutants also create fresh targets. A whole-scratch or worktree removal is the wrong granularity when the sibling source, build receipts, raw controls or exact executable must remain.
- Only registered target/profile outputs from a known producer. Active, unpublished, dirty, legacy/unregistered, moved, unknown, prior-refused, protected, baseline and unique-evidence items are retained. Do not scan or reclaim arbitrary project/user/scratch paths, Git refs/worktrees, session histories, toolchain, dependency cache or credentials. The owner elected to leave unpublished historical Git/T3 state locally as-is. #391 stays in Claude's lane until separately released.
- Recoverability ratings 1–4 are candidates once proved regenerable or durably recovered; 5–6 retain necessary compact, sanitized project evidence on GitHub (or a separately approved private archive); ratings 7–10/unknown retain until individually verified. A short-lived Actions artifact is not a durable archive if it is the sole copy of necessary evidence. Record material differences, unique failures, uncertainties and exact provenance, not redundant images or gigabytes of regenerated binaries. Preserve current latest native baseline and any still-needed historical executable.

## Manager completion checklist (#440)

[Owner class approval](https://github.com/TrainerX493/BDRPG/issues/440) covers completed, reproducible BDRPG-generated outputs, not a blanket directory deletion. At each terminal merged/closed PR or issue, the managing agent completes these steps without individual owner prompts for eligible rows (platform approvals still apply):

1. **Preserve the record.** Verify exact recoverable GitHub source and compact useful nonsecret PR/issue evidence. Redundant captures, logs and binaries within verified retirement scope are to be deleted, not copied into another archive. If a unique required artifact lacks durable evidence, hold it and fix the evidence first.
2. **Retain only what is needed.** At rest keep at most three routine build outputs, all qualified releases: the latest useful integrated baseline, current candidate if needed, and owner-acceptance build if needed. Failed/pre-fix controls are not baselines. Active verification/controls may temporarily exceed the cap; retire them when verified terminal. Never evict a genuine hold to meet the cap. Protect source, worktrees/refs, owner data, signed/pinned and unique required evidence, toolchain/dependency caches, active/unknown/unverified and previously refused scopes.
3. **Execute eligible cleanup.** Use the existing supported ordinary guarded Cargo cleanup for a separately independently verified exact target/profile, never a whole scratch or worktree removal. Confirm the serial build/cleanup lane is idle; verify the normal Cargo marker, exact clean source revision/reflog provenance, stable path/ownership/link identity, no active lease or relevant/unknown process, and protected sibling/evidence hashes. Require the normal verbose dry-run to match the exact selected profile/path set; recheck before launch. Only a normal in-place `.rustc_info.json` refresh with the same regular file identity, ownership, mode/link count and valid Cargo metadata is allowable; other drift is HOLD.
4. **Verify and record.** Confirm the selected profile is absent and protected source, sibling and evidence unchanged. Record the command, result, and observed physical free-space change (statfs and conservative Btrfs bound if available, not logical allocation). Record actual completion, no eligible output, or HOLD reasons in the PR/issue or a compact linked receipt. Stop at ambiguity, refusal, interruption or uncertain postcondition; no retry, rework, reroute, marker repair or permission override.

Periodically, while the lane is idle, the manager reconciles previously verified eligible legacy rows with the same fresh per-row checks. Age or process exit is not authority. This is an ordinary manager workflow, not a new deletion engine: the registry below remains report-only, production apply remains disabled, and #441/#423 remain held. No ordinary cleanup may be used to repeat those or any other refused scope. Unclassified/mixed or otherwise unsupported artifacts remain held. #440 stays open until operational completion and legacy progress are confirmed.

## Routine trigger (report-only registry)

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

## Guarded scoped process review (#416 / #418; explicit opt-in draft)

The [actual #415 registered producer](https://github.com/TrainerX493/BDRPG/pull/415#issuecomment-8229822088) sealed and published, but default handback returned `PROCESS_CHECK_UNAVAILABLE`; report retained its active lease with no plan. That refusal stands. #416 proved a fixture-only predicate. #418 wires a separate reviewed handback/report grant, still off by default. **Do not use on real targets until the owner separately approves the exact proof and operation. Production apply remains disabled.**

After independently verifying the registered target, durable receipt and quiescence, obtain private context. Illustrative commands (do not execute this example):

```sh
tools/generated-cleanup.py process-review-context ID --operation handback \
  --ref z-stack-evidence --pin PIN --path pr-N/handback-receipt.json --receipt-sha256 RECEIPT_SHA
# Independently prepare the exact private review envelope; obtain owner approval of its SHA.
(umask 077; set -o noclobber; tools/generated-cleanup.py authorize-review ID --operation handback \
  --proof review-NONCE.json --sha256 REVIEW_SHA --confirm \
  --ref z-stack-evidence --pin PIN --path pr-N/handback-receipt.json --receipt-sha256 RECEIPT_SHA > "$PRIVATE_AUTH")
# Only after successful authorization, with the new private receipt:
jq -er .activation_token "$PRIVATE_AUTH" | tools/generated-cleanup.py handback ID \
  --ref z-stack-evidence --pin PIN --path pr-N/handback-receipt.json --sha256 RECEIPT_SHA \
  --process-review-sha256 REVIEW_SHA --process-review-token-stdin
# A later exact report requires a DIFFERENT nonce and separately approved digest:
tools/generated-cleanup.py process-review-context ID --operation report
# Prepare a fresh envelope and authorize-review as above, with --operation report,
# no receipt flags and a distinct new private output receipt.
jq -er .activation_token "$NEW_PRIVATE_AUTH" | tools/generated-cleanup.py report --id ID \
  --process-review-sha256 NEW_REVIEW_SHA --process-review-token-stdin
# Revoke an unused grant instead:
tools/generated-cleanup.py revoke-review ID --sha256 REVIEW_SHA --confirm
```

- Prepare `review-NONCE.json` in the private registry's `process-reviews/` directory (0700; regular, single-linked 0600 file, nonsymlink private ancestors). The envelope schema is `bdrpg-generated-process-review-v1`: exact context `binding`, random 32-hex `nonce`, `issued_at`/`expires_at` (wall seconds), `issued_boot_ns`/`expires_boot_ns` (boot nanoseconds), `processes` and `reviewed_reasons`. Each reason names the same exact PID and a concrete independent justification. The private identity schema is defined by `PROCESS_PROOF_FIELDS` and `validate_process_proofs` in the tool. Both clocks must be within a maximum 120-second interval; stale/reused/mismatched proof holds. Never publish this file, raw identities, unit names or reasons.
- Independent review must establish exact UID/PID start ticks, parent, comm, cgroup, live unit scope and why each opaque process cannot be part of this operation. A matching service/scope is not itself proof. No generic allowlist, blanket unit exclusion or self-approval. Known build/editor, readable relevant paths, unknown opaque PID, reused/changed identity or scope always hold. The reviewed reader rejects restricted or ambiguous procfs mounts; before real activation independently establish the ordinary full host PID view. Do not manufacture system metadata. `--confirm` attests separately obtained owner approval of the exact private digest, target, epoch and operation; it is not a cryptographic identity check. Do not pass it on your own authority. Successful authorization alone emits a private random one-use activation token (only its hash is stored); pipe the private token through stdin, never argv, history, shared logs or a public receipt.
- The locked, private version-3 journal durably consumes an authorized grant before live use checks; revocation and refusal leave terminal tombstones. Record, source, PR, protected receipt, verifier, host namespace, dual clocks and exact private bytes are rechecked before/after the main process predicate, then final unit and current process paths before any lease/plan result. The same report attempt does both process checks; a different operation needs a different digest. Counts are distinct reviewed opaque identities used across those scans. Any HOLD, interruption or uncertain save stops the certified workflow; do not retry, clear a tombstone, downgrade/repair the registry, or use an authorization whose save was uncertain. An older verifier must HOLD when it cannot read version 3. Terminal save failure may have persisted either state: independently reconcile the exact ledger before continuing, never assume HOLD means the prior lease is intact.
- The cooperative lease/lock and immediate descriptor checks do not defeat a hostile process renaming paths or using an already-open descriptor. Require actual quiescence and claim before reuse. Ordinary commands without an explicit grant retain their default fail-closed scan. A report is a snapshot only; never treat it as cleanup approval.

Current verification is isolated synthetic registry, process/unit and Git observations through the actual CLI entry point. Run `python3 -IB tests/generated-cleanup.py`. No real proof was prepared or authorized, no real handback retried, and no real target cleaned in this draft.
