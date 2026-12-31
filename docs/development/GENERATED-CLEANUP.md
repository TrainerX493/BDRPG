# Generated-target retirement (report-only by default)

The GitHub repository is the durable source of truth. [Issue #406](https://github.com/TrainerX493/BDRPG/issues/406) delivered the verified report-only foundation; [#410](https://github.com/TrainerX493/BDRPG/issues/410) adds the guarded execution-stage draft, not production activation. It complements [manual scratch/worktree cleanup](WORKTREE-CLEANUP.md); neither a process/session exit nor age is a handback.

## What this covers

- Private normal Cargo targets: root `target/`, `desktop/target/`, `desktop/target-iteration/` in registered worktrees, and explicitly dedicated targets under a `review-*` or `probe-*` scratch root. Existing build and verification commands create these; independent tests, probes and mutants also create fresh targets. A whole-scratch or worktree removal is the wrong granularity when the sibling source, build receipts, raw controls or exact executable must remain.
- Only registered target/profile outputs from a known producer. Active, unpublished, dirty, legacy/unregistered, moved, unknown, prior-refused, protected, retained-baseline and unique-required-evidence items are held. Do not scan or reclaim arbitrary project/user/scratch paths, Git refs/worktrees, session histories, toolchain, dependency cache or credentials. The owner elected to leave unpublished historical Git/T3 state locally as-is. #391 stays in Claude's lane until separately released.
- Recoverability ratings 1–4 are candidates once proved regenerable or durably recovered; 5–6 retain necessary compact, sanitized project evidence on GitHub (or a separately approved private archive); ratings 7–10/unknown retain until individually verified. A short-lived Actions artifact is not a durable archive if it is the sole copy of necessary evidence. Record material differences, unique failures, uncertainties and exact provenance, not redundant images or gigabytes of regenerated binaries. Preserve current latest native baseline and any still-needed historical executable. A terminal completed review does not need a second copy of its binary or redundant raw output once exact source and sufficient useful GitHub evidence are verified.

## Routine trigger

[Owner direction #440](https://github.com/TrainerX493/BDRPG/issues/440): retire completed reproducible builds without routine per-target owner approval; retain at most three routine native release targets at rest, plus genuine holds and in-flight verification. The manager owns the terminal cleanup step. A process exit or age is never a handback.

The manager registers a new dedicated target before Cargo creates it, claims before reuse, seals the normal output and publishes a compact useful receipt. Run handback and the post-merge sweep from a managing checkout outside the producer. Open/reopened/moved PRs, changed source, active leases, relevant or unknown processes, missing markers and unverified evidence remain HOLD. Forty-eight hours is a review signal, not permission.

### Manager policy (first ordinary-profile slice)

Disabled until the exact verifier is independently reviewed, the isolated real-command witness passes, and a separate production pilot is approved. Class authorization is #440, not a new owner prompt per target. Neither the old `apply --confirm` nor any scoped process-review grant provides manager authority.

```sh
tools/generated-cleanup.py manager-policy status
# Only after the separate activation decision:
tools/generated-cleanup.py manager-policy enable --tool-sha256 REVIEWED_TOOL_SHA256 \
  --host-context-sha256 INDEPENDENT_FULL_HOST_SHA256
# Add --managed to new register commands; run ordinary guarded builds/tests
# through the managing checkout (same slot; no shell/command rewrite):
"$MANAGING_CHECKOUT/tools/generated-cleanup.py" manager-slot -- tools/build-desktop.sh
# After merge, verified evidence and explicit terminal disposition:
tools/generated-cleanup.py sweep
tools/generated-cleanup.py sweep --execute
# At most eight successful retirements per invocation; --limit 1..8.
tools/generated-cleanup.py manager-policy disable
```

The host binding must come from an independently verified, trusted full-host execution context, not the verifier's own status or a restricted runner. Prove the cache is covered by that ordinary host PID view. The expected digest is SHA-256 of compact sorted-key UTF-8 JSON (ASCII escapes) containing `boot_id`, `pid_namespace`, `mount_namespace`, `user_namespace`, `uid`, `root_identity` and `cache_identity` (the last two are `[device, inode]`). Match the actual host namespace links and identities from that independently trusted view. The verifier checks the binding at activation, each sweep and before launch, rejects nested or restricted proc mounts, and never claims its own namespace identity proves completeness. Absent independent evidence, changed boot/namespace/cache, or unavailable visibility means HOLD; do not manufacture the digest. The isolated injected fixture policy has no production binding and cannot activate production.

New `--managed` registrations admit only ordinary `dev` or `release` profiles before creation; never adopt legacy or `all` targets. Keep the active lease until merged PR, source and compact evidence qualify for terminal handback. Add exactly one `--manager-disposition retire|baseline|candidate|owner-acceptance` to the normal handback below. A named slot reserves a qualified native desktop release (baseline role for baseline, build role otherwise); lease and disposition save together. A missing disposition leaves the lease active. To replace an occupied slot, pass `--replace OLD_ID` on the new handback. A baseline replacement must have a strictly newer integrated merge on live master with matching group, manifest and Rust pin. Both exact source trees must match their respective integrated trees; verified detached squash-trial equivalents are valid (not literal trial ancestry). Missing source correspondence HOLDs. The replacement must still qualify when the old baseline is cleaned. Remove a no-longer-needed candidate or acceptance slot with `manager-release candidate|owner-acceptance ID`. An unqualified/missing former keep is freed from the slot but remains nondeletable HOLD; no silent eviction. Claim before reuse resets an eligible disposable target to pending. Kept releases are snapshots; build a new registration to replace them. At most three routine kept releases, plus genuine holds and in-flight work.

Manager sweep holds the shared slot then registry lock, recomputes the exact guarded dry-run/cleanup plan and persists intent before launch. The direct child inherits the slot; unresolved journal entries also block new managed command launches if the parent disappears. Ordinary manager process checks use the pinned, unrestricted proc view with identity, credential, cwd/exe and open-file/mapping observations. Unknown, unreadable, differently rooted or mounted tasks HOLD without exceptions; no PID, paths, command line or environment are published or retained by the scan. This is cooperative observation, not protection against an arbitrary future writer. The real pilot must pass the ordinary checks; a HOLD is not working automation. Verifier changes turn the policy off pending re-review. No process-exit hook.

Actual normal Cargo deletes the selected profile, not relocates it. Publish only sufficient compact useful PR evidence and durable exact source, not duplicate binaries or redundant raw output. An in-place, valid Cargo-generated `.rustc_info.json` refresh is recorded by hash only if regular file identity, mode, ownership/link count and all other selected/sibling/protected data remain unchanged. Never reseal to launder drift. An interrupted, uncertain or refused attempt is not retried; an immutable prior success with later drift is reported separately, never re-deleted or credited again. All-held sweeps report no reclamation. The journal records actual free-space observations, not logical-byte estimates.

Run the terminal manager sweep immediately after verified handback/merge; reconcile while the shared slot is idle. #423 remains held. Legacy adoption, mixed and markerless artifacts, nonzero/abandoned producers, worktrees/refs and other data are outside this first slice.

For example, after creating the dedicated private parent directory, but before Cargo creates the target (replace illustrative worktree, PR, IDs and hashes; no hook):

```sh
tools/generated-cleanup.py register --worktree worktrees/review-i123 \
  --target review-i123-types/types-target --manifest desktop/Cargo.toml \
  --profile dev --role build --pr 456
# With enabled manager policy, add --managed to register and use manager-slot
# around the normal guarded pinned all-target type checks in that new private target.
# After saving real receipts:
tools/generated-cleanup.py seal ID --producer-sha PRODUCER_SHA256
tools/generated-cleanup.py receipt ID --recoverability 3 \
  --recipe "Pinned Rust, locked offline all-target type check" \
  --file pr-456/producer.json PRODUCER_SHA256 > handback-receipt.json
# Publish the sanitized producer evidence and proposal together to the evidence branch.
# For --managed, wait for merge and append --manager-disposition retire (or a keep slot).
tools/generated-cleanup.py handback ID --ref z-stack-evidence \
  --pin EVIDENCE_COMMIT --path pr-456/handback-receipt.json --sha256 RECEIPT_SHA256
tools/generated-cleanup.py report --id ID  # use sweep for managed records
```

The compact producer JSON must have schema `bdrpg-generated-producer-v1`, the returned registration `id`, `epoch`, exact `source_head` / `source_tree`, Rust `pin`, `manifest`, `profile`, actual short sanitized `command`, `exit: 0` and `finished_at` (epoch seconds, within the registered/sealed build interval). This is a manager-attested record of execution, not evidence that this prototype ran Cargo. Hash those exact bytes for `seal --producer-sha` and include that file among the named pinned evidence. Preserve the real build/test/guard and material proof separately as necessary; a typed receipt cannot decide whether evidence is sufficient without independent review.

The pinned receipt binds the target registration, lease generation, exact source/PR and named material evidence hashes; an opaque target commitment also binds the exact private paths, identities and seal without publishing them. The report rechecks the live protected ref and fetched bytes, live PR/source and target, not a boolean “published” flag. It does not fetch or update local Git refs: missing commit objects or unavailable GitHub checks HOLD. `ELIGIBLE` includes a machine-readable `dry_run_argv`, `proposed_clean_argv`, record and plan digests. `HOLD` has a reason and no removal plan; an exact unregistered lookup (`report --target <relative-target>`) is HOLD_UNKNOWN without inspecting the target. `claim ID` reactivates the durable lease before reuse (on an already handed-back target the prior seal must still match); `hold ID --reason prior-refusal` permanently protects a refusal. Legacy baselines registered with `--role baseline --baseline-group GROUP` retain the original historical holds. Only the new managed policy performs explicit verified slot replacement; no automatic reclassification of old entries.

The old production CLI apply is disabled before any registry/probe. A positive report is a snapshot, not authority. The guarded fixture interface is `apply ID --plan-sha256 EXACT_FRESH_PLAN --confirm` (available only to the injected new synthetic fixture backend in this draft). It recomputes the command and exact plan; it does not execute JSON argv. A private persisted attempt and exclusive registry lock protect the cooperative lease, actual normal verbose dry-run must exactly list the selected target/profile paths, then live identity/source/ref/evidence/lease/process/free guards are rechecked immediately before normal Cargo. Intent is durable before launch; any refusal, interrupted/uncertain action or unexpected postcondition remains held, with no retry or alternate removal. Success records selected absence, protected sibling/source, exit and observed free space; repeat is receipt-only. Never fabricate a marker or clear a refusal.

The normal Cargo path still resolves names after launch. An exclusive cooperative lock and immediate FD/identity checks do not defeat a hostile or uninstrumented process renaming paths or using a target concurrently. Require quiescence, claim before reuse, and fail closed on detectable changes. The new manager sweep remains report-only until explicitly activated for independently reviewed exact verifier bytes; no production activation or recurring hook is performed by this draft. Do not delete the registry to clear protections.

The attempt receipt records actual available space before and after an independently authorized single-target action (statfs and conservative Btrfs estimate if available). Logical or reflink byte totals are not promised reclaim. The receipt must identify the exact command, profile, scope, target identity, exit and protected evidence. If an output is already absent, report that without claiming it was removed by this tool.

## Verification

Run `python3 -IB tests/generated-cleanup.py` in a clean review checkout. It uses disposable filesystem/Git fixtures and injected GitHub/space observations; the direct CLI disabled/help paths use an isolated HOME. The unit fixture suite exercises no real Cargo, systemd, GitHub/production registry or production targets; the draft does not alter CI. Actual installation/activation and supported guarded dry-run path review remain a separate owner-approved step.

The managed real-command witness is `python3 -IB tests/generated-cleanup-cargo-fixture.py --run-new-managed-synthetic-fixture`, only on an independently approved isolated test worker with the installed pinned toolchain. It creates a fresh private synthetic registry/PR/evidence, first proves a harmless guarded systemd scope holds the inherited slot after the wrapper closes it, builds both normal profiles, uses the manager handback/disposition and sweep entry points, verifies exactly one actual guarded dry-run and clean of dev, checks protected release/source/marker and metadata receipt, and repeats without another command. No reviewed opaque-PID exceptions, no real production activation. If ordinary process visibility, installed tools or space are unavailable, preserve the fixture and report the blocker; do not redirect to a real target.

The legacy independent real-command witness uses `python3 -IB tests/generated-cleanup-cargo-fixture.py --run-new-synthetic-fixture --approved-processes PRIVATE_REVIEWED_FILE --sha256 EXACT_SHA`. The first attempted witness held before Cargo on its process check; a later read-only audit found inaccessible metadata on same-UID manager/desktop helpers (the original exact reason was not captured). A fresh synthetic witness alone may carry a privately reviewed exact PID/start-time/UID/cgroup/unit proof, bound into its plan; production default remains fail-closed. Live systemd unit identity must still match. Always hold unknown/changed identities, known compiler/editor processes, and any readable relevant cwd/executable, even for a listed process. Proof file/hash is explicit, never a generic process or scope allowlist; keep actual identities private. It always makes a new private scratch, local synthetic Git source/evidence and tiny dependency-free Cargo crate, uses real pinned guarded builds for normal marker creation and cleans only its dev profile (protect release and source). No existing target, live GitHub/registry or owner desktop. Mocked PR/protected-ref transport is explicitly synthetic; filesystem/Cargo/space/command receipts are actual. Retain the private fixture evidence for review.

## Guarded scoped process review (#416 / #418; explicit opt-in draft)

The [actual #415 registered producer](https://github.com/TrainerX493/BDRPG/pull/415#issuecomment-8229822088) sealed and published, but default handback returned `PROCESS_CHECK_UNAVAILABLE`; report retained its active lease with no plan. That refusal stands. #416 proved a fixture-only predicate. #418 wires a separate reviewed handback/report grant, still off by default. **Do not use these grants on real targets until the owner separately approves the exact proof and operation. A grant never provides apply authority; the old explicit apply remains disabled on production.**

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

Current verification is isolated synthetic registry, process/unit and Git observations through the actual CLI entry point. Run `python3 -IB tests/generated-cleanup.py`, including the managed policy fixtures (simulated cleanup in disposable stub targets, ordinary descriptor-based synthetic process observations and a harmless child slot-retention test). No production authorization, real handback retry or owner-target cleanup is performed by this draft.
