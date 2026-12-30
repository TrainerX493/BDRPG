# Verification strategy

A correct serializer can still save the wrong project. [#159](https://github.com/TrainerX493/BDRPG/issues/159) sets three objectives for [Master §14](MASTER-DEVELOPMENT-DIRECTIVE.md#14-formal-verification), not a quota of Bend declarations. This strategy approves no theorem, rewrite or production dependency. Research proceeds alongside ordinary editor work and targeted fixes.

## Three correctness objectives

1. **Authoring.** For every supported initial editor state and permitted history of inputs and environment events, execution must follow independent, owner-approved interaction and transaction rules. **1A** derives input ownership, command authorization and target. **1B** checks exact transaction effects, rejections, identities, Undo and Redo. **1C** interleaves both with actual feedback, including delayed results that affect the next decision. Compare every observable prefix, not just the final map.
2. **World.** For every supported authored dungeon, body, query and relevant runtime history, require compiler and runtime observations to match mathematical rules derived independently from Authored Data. Cover geometry, topology, occupancy, support, traversal, obstruction identity and order, permissions and supported effects. Keep the [three traversal checks](adr/0006-traversal-validity.md) independent.
3. **Persistence.** For every supported project, initial storage state and permitted operation and environment history, require outcomes allowed by independent preservation, commit and recovery rules. Include migration, failure and interruption. Distinguish what committed, what remains recoverable and what the editor can know.

Check safety across all reachable states, including failures. Require exact equality for deterministic observations. For genuine nondeterminism, restrict the whole trace to independently specified alternatives. Numerical tolerances cannot change discrete decisions, identities, legal grazing or obstruction order. Only approved rules resolve ties.

Check progress separately. Under stated assumptions about a healthy environment and fair scheduling, valid operations that remain enabled must complete. Silently dropping them or refusing them forever fails.

## Staged coverage

[Historical failures](reviews/I94.md) motivated [spatial](reviews/I95.md) and [editor](reviews/I96.md) research. The proofs below establish properties of Bend models only.

| Root | Proven scope | Remaining work |
|---|---|---|
| Authoring | [Deletion](FORMAL-VERIFICATION.md#laws) preserves integrity on well-formed graphs and fixes membership on all graphs, not counts or order. [Diagnostic identity](FORMAL-VERIFICATION.md#diagnostic-identity) covers each status and display given catalogues and choices, not their production. | Start with native dialog authorization (#151/#158), then field ownership (#114/#142). Check a real transaction across refusal, commit and branching history with ID retirement. Then connect routing to outcomes. |
| World | [Plan and heading](FORMAL-VERIFICATION.md#approved-connection-laws) cover ordered connections and heading requests, including invalid inputs. [Integer first contact](FORMAL-VERIFICATION.md#first-contact) covers supplied solids and axis-aligned queries: clear or exact leg, distance, original rank and source. | Derive solids and routes from authored maps: since 2026-12-25 [a test does](../verification/production-97/README.md), on generated maps without ramps, and no proof does. Justify continuous geometry and machine arithmetic separately. Connect physical results to permissions, runtime effects and Preview after edits (#121). |
| Persistence | [UW1](FORMAL-VERIFICATION.md#never-replace-unseen-work) covers which version of a project a save may replace, with several editors, outside changes and crashes at any step, and that a save nothing gets in the way of goes through. Not disk faults, power loss or recovery. [SM1](FORMAL-VERIFICATION.md#without-the-unsaved-mark-everything-is-saved-sm1-not-signed), not signed, covers that without the unsaved mark the file has everything in the project, taking it that a file gives back what was written into it. | Check logical round trips preserving IDs, allocation marks and metadata: since 2026-12-30 [a test does](../verification/saved-mark-163/README.md#the-model-and-the-real-code) on generated histories, and no proof does. Then address [commit and recovery](https://github.com/TrainerX493/BDRPG/issues/98) under explicit storage and concurrency assumptions. Round trips alone cannot establish durability. |

For each slice, map actual functions, adapters, information loss, bounds, exclusions and trusted components. Account for every new entry path. Report [model proofs and production evidence](adr/0012-formal-verification-boundaries.md) separately. The [exhaustive heading check](FORMAL-VERIFICATION.md#connection-fixture) covers only lists of up to two exits within its stated bounds. [Another](../verification/production-97/README.md) (2026-12-25) covers every question that the Browser Workshop can ask, the only user of that rule. [Sampled Rust parity](FORMAL-VERIFICATION.md#rustbend-parity) tests particular inputs. None of them proves [formal production correspondence](https://github.com/TrainerX493/BDRPG/issues/97), which must relate the actual implementation and adapters to the specification. [#97's record](reviews/I97-PRODUCTION-CORRESPONDENCE.md) maps each signed law to its code and what ties them.

## Cross-root composition

Check each handoff in every permitted interleaving. All three objectives share this contract. It does not require frame-by-frame synchronization.

**Bind the request.** Producer and consumer must agree on the operation, project, open document instance, target map and current Revision or explicitly authorized snapshot. Bind a project save to its complete set of map revisions, metadata and destination. Require the authored, compiled and encoded representations to preserve the specified observations. Matching labels alone do not establish this: Undo can restore a Revision number without rolling back retired IDs. A save of the earlier snapshot can report its own result, but cannot clear newer allocation changes or settle a later request.

**Check each effect.** Track the pending request, not just its target. At use, publication and callback, reject duplicate effects or those no longer authorized after an edit, switch, reopening, cancellation or superseding request. A result may count as current only if it still matches the current context. Otherwise permit only explicitly retained uses of that snapshot. Only matching feedback settles a request; dispatch is not success. Report a rejected command without changing Authored Data, advancing its Revision or altering history.

**Declare lag.** Specify which older view may remain, how users can tell, what it may drive and when it expires. In these examples, A and B are distinct document instances with identical map IDs and revision numbers:

| History | Permitted | Incorrect |
|---|---|---|
| A valid command targets map X, then Y becomes active. | Apply once to X if still authorized, otherwise refuse. | Retarget the command to Y. |
| A advances to R2 while Preview shows R1. | Show R2 as pending, or keep Preview explicitly pinned to R1 and labeled as older while R2 compiles. | Present R1 collision data as current, mix it with R2 or let a late R1 compile replace R2. |
| Save starts for A at R1, then B opens. | Finish the authorized A snapshot at its destination and report that result for A. | Serialize B, clear B’s dirty state or dismiss B’s pending save. |
| A advances to R2 before the R1 save callback. | Acknowledge the confirmed R1 commit; leave unsaved R2 dirty. | Mark R2 saved or overwrite a newer result with late feedback. |

## Before proving a slice

- Derive expectations from inputs and owner-approved rules, never from implementation answers or inferred subjective intent. Regenerate production observations from pinned code and inputs, and check for drift against the recorded results. Reject circular definitions, hardcoded verdicts, pasted results, impossible premises, weakened helpers and unsafe shortcuts.
- Replay historical cases. Require legitimate successes and refusals. Exhibit inputs that falsify the proposed claim for broken models (always accept, always reject, wrong target, stale context). In a separate control, require the checker to reject a deliberately invalid proof at the intended obligation, not just fail on a broken script. Also show that mutations to actual production paths change the observed results and fail the checks.
- Propose the precise domain, observations and assumptions for each slice. Have a fresh reviewer read the exact type without its name and challenge its [helpers and domain](reviews/I26.md). Pin the interpretation, type, domain, transitive definitions and toolchain. Hashes detect drift, not weak semantics.
- The owner signs each locked law: its exact statement and the definitions it mentions. Changing either needs a new signature; check against the owner's recorded signature, not a regenerated local manifest. Everything else (pinned inputs, manifests, translations, adapters, proof sources and replays) goes through independent review, not owner approval. Retain the [verification gate](FORMAL-VERIFICATION.md#gate).
