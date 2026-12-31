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

Disabled by default. Do not enable this draft or run a real sweep before independent review of the exact verifier, completion of the isolated execution witness, and separately coordinated production activation. The class authorization is recorded in #440; an enable action attests review of one verifier revision, not approval of each target. The old `apply --confirm` and exact process-review grant are not used by this policy.

```sh
# Inspect only; empty/missing registry remains disabled.
tools/generated-cleanup.py manager-policy status
# After review and coordinated activation, use the exact independently checked
# tool_sha256 from that report, not an arbitrary hash or executable.
tools/generated-cleanup.py manager-policy enable --tool-sha256 REVIEWED_TOOL_SHA256
# Explicit new registered profile only (add --managed to register below).
# Hold the same cooperative slot around actual ordinary managed commands.
# From the producer checkout, use the reviewed managing checkout's tool:
"$MANAGING_CHECKOUT/tools/generated-cleanup.py" manager-slot -- tools/build-desktop.sh
# Run the normal handback after sufficient evidence is on GitHub.
# After verified merge and terminal handback, run this manager completion step:
tools/generated-cleanup.py sweep
tools/generated-cleanup.py sweep --execute
# Reconcile bounded batches while idle; --limit 1..8 controls actual attempts.
# Disable between batches (does not interrupt a running command):
tools/generated-cleanup.py manager-policy disable
```

The latter two sweep commands are respectively report and execution: the manager recomputes each plan under the slot then registry lock, performs the ordinary exact guarded Cargo dry-run and cleanup with durable intent/receipt and actual space readings. No report, user-supplied plan digest, old grant, shell argv from JSON, or process exit can itself authorize it. When the tool bytes change, execution is disabled pending re-review/enable. Registration uses `--managed` with an enabled policy and `--profile dev` or `release`; existing registrations are not retroactively enlisted, and `all`/legacy/markerless targets are not in this slice. Use `manager-slot --` around every managed build, test, native editor or verification command that uses a target; keep the persistent lease until actual terminal handback. It preserves the existing guarded invocation (it is not a memory-limit wrapper). Other owner sessions may not cooperate, so ordinary live process and path checks still fail closed. No attempt to override an unknown process or reuse an old refusal. A live activation pilot must actually pass these gates; if the ordinary process check is unavailable, report the HOLD rather than claiming working automation.

The three named retention slots are `baseline`, `candidate`, and `owner-acceptance`. Before sweeping, assign any still-needed qualified managed native release:

```sh
tools/generated-cleanup.py manager-keep baseline ID
tools/generated-cleanup.py manager-keep baseline NEW_ID --replace OLD_ID
tools/generated-cleanup.py manager-keep owner-acceptance ID
# Only after the owner acceptance or candidate dependency ends:
tools/generated-cleanup.py manager-release owner-acceptance ID
```

IDs must be distinct, terminal, source/evidence-verified release builds. The baseline role is chosen at registration; replace only with a verified newer compatible baseline, and the old one remains held if the replacement ceases to qualify. Candidate/acceptance slots use role build. The manager records genuine need, releases slots when finished, and never evicts an active, unique-required-evidence or protected target just to satisfy the cap. Open/active work already has a durable lease; temporary controls can exceed three while needed. New managed non-slot finished profiles are retired rather than archived. Old baseline and historical native release dispositions remain held outside this first slice. No worktree/source, markerless/mixed review artifacts, prior-refused scope or old unregistered output is adopted here.

Review artifacts should contribute compact sufficient receipts and useful evidence to the PR or evidence branch, not duplicate binaries, every raw log or entire scratch trees. Actual target cleanup deletes the selected profile; the only private extra is the existing bounded attempt log/journal proving exactly what ran. Results record physical space, not theoretical logical sizes. A normal in-place Cargo-generated `.rustc_info.json` refresh during a managed dry-run/clean is recorded by hash and permitted only with unchanged regular file identity, mode, ownership/link count, valid Cargo JSON and unchanged selected/sibling/protected metadata outside that file (no seal rewrite). Any other protected change, refusal, interrupted or uncertain attempt stops the batch; its durable disposition is not automatically retried.

The existing handback remains the terminal gate. The immediate one-lane manager sweep after merge/verified handback and an idle reconciliation report cover interruptions; do not wire a process-exit hook or require the owner to approve every registered row. Legacy adoption, mixed artifacts and nonzero/abandoned producer evidence need separate proven admission; they remain report-only here. The held #423 approval-window work is unrelated to this routine policy.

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
tools/generated-cleanup.py handback ID --ref z-stack-evidence \
  --pin EVIDENCE_COMMIT --path pr-456/handback-receipt.json --sha256 RECEIPT_SHA256
tools/generated-cleanup.py report --id ID
```

The compact producer JSON must have schema `bdrpg-generated-producer-v1`, the returned registration `id`, `epoch`, exact `source_head` / `source_tree`, Rust `pin`, `manifest`, `profile`, actual short sanitized `command`, `exit: 0` and `finished_at` (epoch seconds, within the registered/sealed build interval). This is a manager-attested record of execution, not evidence that this prototype ran Cargo. Hash those exact bytes for `seal --producer-sha` and include that file among the named pinned evidence. Preserve the real build/test/guard and material proof separately as necessary; a typed receipt cannot decide whether evidence is sufficient without independent review.

The pinned receipt binds the target registration, lease generation, exact source/PR and named material evidence hashes; an opaque target commitment also binds the exact private paths, identities and seal without publishing them. The report rechecks the live protected ref and fetched bytes, live PR/source and target, not a boolean “published” flag. It does not fetch or update local Git refs: missing commit objects or unavailable GitHub checks HOLD. `ELIGIBLE` includes a machine-readable `dry_run_argv`, `proposed_clean_argv`, record and plan digests. `HOLD` has a reason and no removal plan; an exact unregistered lookup (`report --target <relative-target>`) is HOLD_UNKNOWN without inspecting the target. `claim ID` reactivates the durable lease before reuse (on an already handed-back target the prior seal must still match); `hold ID --reason prior-refusal` permanently protects a refusal. Legacy baselines registered with `--role baseline --baseline-group GROUP` retain the original historical holds. Only the new managed policy performs explicit verified slot replacement; no automatic reclassification of old entries.

The old production CLI apply is disabled before any registry/probe. A positive report is a snapshot, not authority. The guarded fixture interface is `apply ID --plan-sha256 EXACT_FRESH_PLAN --confirm` (available only to the injected new synthetic fixture backend in this draft). It recomputes the command and exact plan; it does not execute JSON argv. A private persisted attempt and exclusive registry lock protect the cooperative lease, actual normal verbose dry-run must exactly list the selected target/profile paths, then live identity/source/ref/evidence/lease/process/free guards are rechecked immediately before normal Cargo. Intent is durable before launch; any refusal, interrupted/uncertain action or unexpected postcondition remains held, with no retry or alternate removal. Success records selected absence, protected sibling/source, exit and observed free space; repeat is receipt-only. Never fabricate a marker or clear a refusal.

The normal Cargo path still resolves names after launch. An exclusive cooperative lock and immediate FD/identity checks do not defeat a hostile or uninstrumented process renaming paths or using a target concurrently. Require quiescence, claim before reuse, and fail closed on detectable changes. The new manager sweep remains report-only until explicitly activated for independently reviewed exact verifier bytes; no production activation or recurring hook is performed by this draft. Do not delete the registry to clear protections.

The attempt receipt records actual available space before and after an independently authorized single-target action (statfs and conservative Btrfs estimate if available). Logical or reflink byte totals are not promised reclaim. The receipt must identify the exact command, profile, scope, target identity, exit and protected evidence. If an output is already absent, report that without claiming it was removed by this tool.

## Verification

Run `python3 -IB tests/generated-cleanup.py` in a clean review checkout. It uses disposable filesystem/Git fixtures and injected GitHub/space observations; the direct CLI disabled/help paths use an isolated HOME. The unit fixture suite exercises no real Cargo, systemd, GitHub/production registry or production targets; the draft does not alter CI. Actual installation/activation and supported guarded dry-run path review remain a separate owner-approved step.

The explicit independent real-command witness uses `python3 -IB tests/generated-cleanup-cargo-fixture.py --run-new-synthetic-fixture --approved-processes PRIVATE_REVIEWED_FILE --sha256 EXACT_SHA`. The first attempted witness held before Cargo on its process check; a later read-only audit found inaccessible metadata on same-UID manager/desktop helpers (the original exact reason was not captured). A fresh synthetic witness alone may carry a privately reviewed exact PID/start-time/UID/cgroup/unit proof, bound into its plan; production default remains fail-closed. Live systemd unit identity must still match. Always hold unknown/changed identities, known compiler/editor processes, and any readable relevant cwd/executable, even for a listed process. Proof file/hash is explicit, never a generic process or scope allowlist; keep actual identities private. It always makes a new private scratch, local synthetic Git source/evidence and tiny dependency-free Cargo crate, uses real pinned guarded builds for normal marker creation and cleans only its dev profile (protect release and source). No existing target, live GitHub/registry or owner desktop. Mocked PR/protected-ref transport is explicitly synthetic; filesystem/Cargo/space/command receipts are actual. Retain the private fixture evidence for review.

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

Current verification is isolated synthetic registry, process/unit and Git observations through the actual CLI entry point. Run `python3 -IB tests/generated-cleanup.py`, including the managed policy fixtures (which simulate the command in disposable stub targets). No real proof was prepared or authorized, no real handback retried, and no real target cleaned in this draft.
