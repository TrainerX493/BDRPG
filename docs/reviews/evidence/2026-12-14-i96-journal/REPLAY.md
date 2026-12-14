# Reproduce the comparisons

From the repository root on x86-64 Linux. The recorded environment used Python 3.14.10 and the [earlier Bend 2.0.40 toolchain](../../../FORMAL-VERIFICATION.md#checker-verdict). Use a clean checkout with those inputs, not live editor projects. No native UI, network, proof attempt or editor modification is needed. Run one command at a time.

```bash
set -euo pipefail
kit="$PWD/docs/reviews/evidence/2026-12-14-i96-journal"
export BEND_HOME="$HOME/.cache/bdrpg/bend-home" BEND_NO_TELEMETRY=1
run() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
(
  cd "$kit/semantics"
  echo '0bf57f0b2dddf871a5a59b82d412f681cd242e6fd8d29c36b9e2a9ed7cb72b83  STUDY.sha256' | sha256sum -c -
  sha256sum journal.md records.py plan.py journal.py | cmp - STUDY.sha256
)
(
  cd "$kit/identity"
  echo 'd310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee  UNSIGNED.sha256' | sha256sum -c -
  (sha256sum identity_law.bend identity_spec.bend identity.bend README.md smoke.bend
   cd "$BEND_HOME"; sha256sum bend2/base.bend bend2/bendtt.lean bin/bend) | cmp - UNSIGNED.sha256
  (cd "$BEND_HOME"
   echo '2ec354c0cdb2fde2d397999aa3753d80777737e3f917b4bc4d788698db0789c9  bend2/effs/write.js' | sha256sum -c -)
)
for name in checks variants; do
  run python3 -IB "$kit/semantics/$name.py" | cmp - "$kit/semantics/$name.txt"
done
for name in observe variants; do
  run python3 -IB "$kit/identity_checks/$name.py" "$kit/identity" | cmp - "$kit/identity_checks/$name.txt"
done
run python3 -IB "$kit/archive.py" docs/reviews/evidence | cmp - "$kit/archive.txt"
for name in batches catalogues; do
  run python3 -IB "$kit/independent/independent-$name.py" "$kit" | cmp - "$kit/independent/independent-$name.txt"
done
```

The [front-end and smoke checks](identity/README.md#reproduce-the-small-check) are separate. Run them individually: expect exactly one TODO, exit 1 for the declaration, then two matching nine-step prints and exit 0 for the smoke example. A generic error is not the expected diagnostic. No proof, no kernel verdict. The natural-number semantics are not claims about JavaScript size limits: the bounded driver emits literals below 2³², uses small ordinals and compares full printed rows. Driver [render.bend](identity_checks/render.bend) is outside the theorem import graph. Neither Python driver treats a timeout, parse error or partial output as a successful comparison. Temporary variants affect only local scratch copies; run with assertions enabled.

## What the probes measure

- [checks.py](semantics/checks.py) exercises malformed seeds, target and identity, simultaneous branches on two maps, a partially allocatable stamp, signed coordinate boundaries and a depth check after 55 additions. Seed 96 generates 384 finite streams on one to four maps. Check one group, one fact per group, and groups from seven random cuts allowing empty groups. [Results](semantics/checks.txt) count each fact **once**, not three times. The input digest includes seed maps, facts and cuts. The output includes 397 Paint and 206 Cancel commands, 319 Foreign and 205 Exhausted refusals. [variants.py](semantics/variants.py) compares actual differing receipts, not import failures.
- [observe.py](identity_checks/observe.py) compares each observation of both Bend definitions with a third finite Python interpretation: 15 focused catalogues/sequences and 144 generated ones, seed 96. Counts are Published 544, Accepted 142, NoPage 2, NoRow 191, NoRelated 42. The [five variants](identity_checks/variants.py) require the original to match first, then a specific changed field at a specific ordinal, with the independent side still matching.
- [archive.py](archive.py) checks original public file digests before reading the selected records. For #82 it joins the shared observable fields to the first two catalogue runs. Rerun the generation **and** the join: the stored transcript alone is not evidence of the executable definitions. In particular the #63 exit summary is not a native parity test. [Which fields are recorded](history.md).
- Implementation anchors at [400dd14](https://github.com/TrainerX493/BDRPG/tree/400dd14aefc26abdc707f44778e20cb4c9bc05b9) are `desktop/src` tree `b01cbd589dbe69d9e13918c09c3337e4dca80fe1`, `crates/editor-model/src` tree `6129d65c69d9f9e72ab8430d44cda3eca633b638`, and `src` tree `cbb9e313c07cd1b9d31ac9ddab2912eb05079c5f`. Compare them before carrying these static observations onto newer code. The historical outcomes do not change when the current implementation changes.

## Independent round

[R1 history and regrouping cases](independent/independent-batches.py) include 12 invalid seeds, 5,632 grouped comparisons and a 52-edit history followed by a new branch. [R1 catalogues](independent/independent-catalogues.py) check 42 hand-expected observations from six additional sequences against both Bend definitions and the finite Python observer. Both scripts here omit one trailing blank line from the review copies. Their transcripts are unchanged.

In the corrected wrong-map variant, both reads and writes in settlement go to slot zero (map 71). It allocates on map 71, not 9. Check that the registry still contains 71 and 9 in order and that the full state for 9 is untouched. Conversely the correct planner changes only map 9. This isolates a wrong destination from an accidental duplicate document.

## Feasibility on one development machine

Finite-state comparison is cheap here, not an estimate of proof cost. Serial Python controls plus campaign took 0.17 s, bad planners 0.05 s. Bounded identity comparisons and their separate five bad definitions took 5.44 s and 1.81 s, with maximum child RSS 152,248 KiB for the latter pair of runs (not the sum across processes). Startup and evaluation included. The journal re-reads prefixes and retains full states for comparison: at least quadratic work for long histories even without large maps. A planner with snapshots is faster on typical inputs; neither Python implementation is a proposed storage system. The [catalogue costs](identity/README.md#boundary-and-cost) separate structural operations from arithmetic and runtime overhead.

## Contract checks

With `kit`, `run` and `BEND_HOME` as above:

```bash
run python3 -IB "$kit/independent/fields.py" "$kit" | cmp - "$kit/independent/fields.txt"
run python3 -IB "$kit/identity_checks/integrity.py" "$kit/identity" --pins-only
run python3 -IB "$kit/identity_checks/integrity.py" "$kit/identity" | cmp - "$kit/identity_checks/integrity.txt"
```

[Additional independent checks](independent/fields.py) match 68 pairs of archived outcome labels and 1,230 synthetic Floor cases. [Integrity checks](CHECK.md) require the fixed digest and the complete ordered eight-entry list. The command without `--pins-only` also checks altered copies in a temporary directory. Those comparisons never modify the real declaration, installed files or signed sources. A successful run means the designated negative controls were **rejected**, not that a proof passed.

[Independent contract check](independent/contract_r1c.py): `run python3 -IB "$kit/independent/contract_r1c.py" "$kit" | cmp - "$kit/independent/contract_r1c.txt"`. This calls the public pin check on eight altered inputs, with both stale and regenerated manifests. Only the original is accepted.

The archive check accepts a shared label across two phases and rejects duplicates within either phase, even with identical exit codes. As a negative control, replacing `if label in values:` with `if key in values:` in a disposable copy of `archive.py` must give `duplicate outcome accepted` before any historical files are read.
