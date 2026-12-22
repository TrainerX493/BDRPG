# #162 ordinary reciprocity: proof and source-gate review

Independent review: **PASS** for the exact R1b mathematical proof and
the independently inspected unsigned semantic lock. Independently
executed source-integrity checks also passed on the exact earlier
package specified below. This is evidence for the candidate, not an
owner signature or a hosted Verify/merge result.

## Meaning and scope

[OR-RC1's exact statement and scope](../../verification/ordinary-reciprocity-162/laws/SPEC.md)
asserts actual Plan validity and two actual directed crossing results
for every positive Nat rise in this particular two-floor cardinal
shape: lower ID 1 at (0,1), upper ID 2 at (0,0). The authored wall
choice is none, one on either facing side, or one on either far side.
For both directions, the result is OnFoot exactly when the rise is at
most 70 saved ticks (0.70 toolbar Elevation inclusive) and there is no
facing Wall; otherwise it is None. Far-side walls do not act as
facing blockers. The expected threshold is literal 70, not read from
the policy being checked. Validity is a conclusion, not a premise.

The proposed single lock covers `reciprocal_classification`; the
checked `facing_marks` and `boundary_witnesses` roots are supporting
evidence. Independent source inspection rebuilt the exact meaning
membership: 62 reached project definition/type blocks, 196 distinct
inter-definition source references and two reached project import
edges, plus the pinned external Base. Self-recursion is contained in
its hashed definition block. The unsigned [lock](../../verification/ordinary-reciprocity-162/laws/OR-RC1.lock.tsv)
is SHA-256 `4fc3d555290d25275597b738b54b8ee6115ac811fe117d63d3c117841c705da2`.
The raw emitted root Type is
`ea6ebe929480ac51f37c72b42a2cd74a3340aa0bf513076580a22cac7dac7126`.

This is a logical graph-link classification, not a general geometry,
physical standing, support, clearance, actor-motion, editor or Rust
refinement proof. The separate [#297 finite graph checks](../../verification/ordinary-default-162/README.md)
and [#300 finite Rust readback](I162-ORDINARY-DEFAULT-RUST-READBACK.md)
are useful corroboration on their own scopes, not a production
correspondence proof for this arbitrary-rise law. #162 remains open.

## Exact mathematical evidence

The [proof and closure](../../verification/ordinary-reciprocity-162/PROOF-SOURCES.sha256)
are byte-identical to the author and independent runs on
base `c9edfcd923474f1cc2114d8d51300b7d76632e29`,
staged proof tree `1c97abf2e7e6c51aca92caee00a0e8bb915da55d`.
The proof source has SHA-256
`fb268ad5d71d148c0ce269ae3f17f3b1ea5cb3333a8b34a8c8af03fb7997d312`.
Pinned Bend 2.0.41 (Base and kernel source/binary verified) and
Lean 4.34.0 were used, separately from any editor or hosted CI.

On 2026-12-22 UTC, author 07:23:45–07:24:10 and independent
07:26:25–07:26:51 both accepted frontend, mathematical verdict and
direct checker of separately emitted stock (all status 0).
Both emitted the same 167-definition book (including every named
root exactly once), SHA-256
`ef03c496ac6fd926006905d2d8cd1d387e2f2253b43517ec35e1136fcb0220fc`.
All three exact root Types and bodies are recorded in
[REPLAY-RECEIPTS.json](../../verification/ordinary-reciprocity-162/REPLAY-RECEIPTS.json),
along with source/tool pins and sealed receipts. The scopes were
exclusive, offline, capped at 6 GiB and zero swap; no OOM events,
guards released.

Independent controls (fresh disposable copies only):

| Control | Actual result |
| --- | --- |
| Actual reach changed to 69, literal expectation unchanged | Frontend rc1 at uphill, 68 vs 69 extra-tick bound |
| Actual reach changed to 71, literal expectation unchanged | Frontend rc1 at uphill, 70 vs 69 extra-tick bound |
| Move a facing Wall to the far side, independent mark expectation unchanged | Frontend rc1 at marks, exact absence/Wall mismatch |
| Replace one required positive witness field with the existing incompatible refused witness, preserving root Type and all 166 other definitions | Direct kernel rc1 at boundary_witnesses |

The first independent stock batch had an ordinary receipt-label defect
after recording the intended 69 rejection (outer rc2). The later
07:33:59–07:34:00 batch completed the other three controls (outer rc0)
without rerunning the stock or 69 control. A frontend's source
judgment rejection is not called a direct mathematical-checker
rejection; the final body-only control reached the pinned checker.

## Independent source-integrity gate

[The additive source-only helper](../../tools/check-ordinary-reciprocity-162-sources.py)
was independently inspected and run at 07:44:24 UTC on exact staged
tree `b9bf0633e336d221ea52597166db0d18f26ce92a`, integration
base `f559bf6139a4161a3290274eb8ab98694f8ec2ba`, package manifest
SHA-256 `c879271759a82aa082d2cf6ff91d35af8d8a288a33e8f32f672c37016faff265`.
The helper hash is
`64561ce7e3b57f71d2969c1fc157936b5ecb3da040453c703ce258bcb8e44a07`.
Only the helper was run over fresh disposable copies of the reviewed
file inventory, never Bend, Lean, Rust or the editor.

24/24 cases matched the exact expected status and diagnostic: stock
rc0, 12 caller/content changes rc1 (caller pin, proof, statements,
semantic lock, emitted Type, receipt metadata, package/proof/lock
manifests, each of the two sibling sources, and the toolchain manifest),
four inventory changes rc1 (missing proof, extra file, extra directory,
directory in place of a file), and seven symlink controls rc1 (package
file, package laws directory, sibling source, sibling policy directory,
toolchain directory, toolchain manifest, dangling package file).
The original candidate pins were unchanged. Sealed receipt manifest
SHA-256 `3763aac6e7f5ffa744c78b45a2460313264f50d572ac039ae724107c7dc56f6d`;
recorded results SHA-256
`cb934350f5b442d9bcc47964d6fc94d54410354680cb6ef5b00b038b3c3b6423`.

This review record and the stable README reference change the package
metadata/outer Verify pin only. The tested helper, lock, proof, Type,
sibling sources and toolchain pins stay unchanged. The positive
source-only gate must be checked with the final documentation package
pin; the reviewed earlier controls are not claimed to have run on
these new metadata bytes. Hosted Verify, exact first-request reference
review and owner signature are separate outstanding gates.
