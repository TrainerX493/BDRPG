# Which obstacle stops a route first? · #95

[The relayed owner decision](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809) approves the [declaration](../2026-12-14-i95-contact/unsigned/contact_law.bend) (`c930d5fea7d4b32c93cb3064566b346156c1a1720ad9ad5a1c050807e5ff766d`) and all [seven inputs](../2026-12-14-i95-contact/unsigned/UNSIGNED.sha256) (`f01e7e2220ac8d3710d14bf34af44730086f37f4ca7a805229887ed61f7363e2`), both SHA-256. The manifest and interpretation keep their original names and bytes from the unsigned study. Check these digests against the decision; changing an approved input requires new approval.

| Check | Result |
|---|---|
| Same declaration at `5f9f5ba`, no proof | Exit 1, one TODO |
| [Proof](../../../../verification/first-contact/proof.bend) at `77bf660d74382fcacbbf707896676eaa52ed7f84` | Bend 2.0.40 and the Lean 4.34.0 build of BendTT accept the equality. [Translated type and digest](kernel.txt), 242 definitions. |
| Substitute reflexivity for the final translated proof | The kernel rejects it at the theorem itself. |
| Drop a unit of travel in the proof helper | The front end rejects `shift`. A broken proof alone does not refute its statement. |
| Give the later solid priority in a tie in the model | The front end rejects `level_pair`. The [finite comparison](../2026-12-14-i95-contact/tests/contract.txt) independently finds rank 1 and tag 58 instead of rank 0 and tag 41, both at distance 2 on leg 0. |
| [Pin controls](pins.txt) | Reject 21 single-byte additions and an unlisted proof module. Editing the excluded example in a copy has no effect. |

## Reproduce

From the repository root in Bash on x86-64 Linux with Python 3.14, the [pinned Bend 2.0.40 and Lean 4.34.0](../../../FORMAL-VERIFICATION.md#checker-verdict) and the locked offline Rust setup. Use the **direct** Lean toolchain on PATH, because the replay uses a fresh HOME. Adapt these installation paths if needed.

```bash
set -euo pipefail
export BEND_HOME="$HOME/.cache/bdrpg/bend-home" BEND_NO_TELEMETRY=1
export ELAN_HOME="$HOME/.cache/bdrpg/elan" CARGO_BUILD_JOBS=2
export PATH="$ELAN_HOME/toolchains/leanprover--lean4---v4.34.0/bin:$PATH"
run() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
e=docs/reviews/evidence/2026-12-14-i95-contact-proof
proof=verification/first-contact/proof.json
digest=a4cf18b9f86c6f350ca326b2663a3108f0c9efe831b58578e8609f2e8bd28e8e
run tools/verify.sh
run python3 -IB docs/reviews/evidence/2026-12-14-i96-diagnostic-proof/pins.py "$proof" "$digest" | cmp - "$e/pins.txt"
run python3 -IB tools/check-bend-law.py "$proof" "$digest" --kernel | cmp - "$e/kernel.txt"
```

The offline suite checks source bytes, not proofs. The [separate replay manifest](../../../../verification/first-contact/proof.json) pins the proof sources, controls, translated type and bytes. It is not an owner signature. `--kernel` checks the whole approved package, stages flat copies, runs the verdict, rechecks the emitted file directly with the rebuilt kernel, runs the controls and verifies restoration. [Trust limits](../../../FORMAL-VERIFICATION.md#trust) still apply.

## What the model and Rust did

Run the [bounded model checks and real kernel checks](../2026-12-14-i95-contact/REPLAY.md) from this checkout. Include the extra `independent/adversary.py` comparison, not the historical pre-fix parser experiment. Compare outputs byte for byte. The Bend evaluator agreed with [422 finite answers](../2026-12-14-i95-contact/tests/parity.txt) and [1,233 further queries](../2026-12-14-i95-contact/independent/adversary.txt). [Ten incorrect definitions](../2026-12-14-i95-contact/tests/variants.txt) each produced the expected wrong answer. Those IO runs use the JavaScript evaluator, not the kernel.

`src`, `Cargo.toml` and `Cargo.lock` match `66f379f`. Both Rust examples intentionally exited **3** with their original output. [Observations](../2026-12-14-i95-contact/kernel/observations.txt) still reports two geometry discrepancies in seven targeted custom maps, including the 44/66 case where the forward step succeeds but standing and returning fail. [First](../2026-12-14-i95-contact/kernel/first.txt) found no disagreement in 364 strictly ordered cases, but eight of 56 exact ties reported the slab rather than the earlier wall. The theorem does not repair or explain the Rust results.

## Independent field checks

[The 15 witnesses](witnesses.bend) compare **each** definition with a literal expected answer, separately from the general proof. For example, a height-one body is clear at both integer poses but meets a flat slab between them. With three stationary legs before a rise, the first obstruction is on leg 4. Standing in an obstacle differs from supplying no legs at all.

After the replay above, run the following in Bash. [The field check](fields.py) compares the 59 selected geometry and Base definitions in both translations, then changes one expected field at a time in a temporary translation. [The direct kernel](fields.txt) rejected the wrong leg, distance, rank and tag at `pauses`, `up`, `ascent` and `inward`, respectively. Neither the witnesses nor the controls are inputs to the general proof.

```bash
set -euo pipefail
export ELAN_HOME="$HOME/.cache/bdrpg/elan"
export PATH="$ELAN_HOME/toolchains/leanprover--lean4---v4.34.0/bin:$PATH"
bend="$HOME/.cache/bdrpg/bend-home"
d=$(mktemp -d "$HOME/.cache/bdrpg/probe-fields.XXXXXXXX")
e="$PWD/docs/reviews/evidence/2026-12-14-i95-contact-proof"
src=docs/reviews/evidence/2026-12-14-i95-contact/unsigned
mkdir -p "$d/.bend"/{bin,bend2} "$d/witness" "$d/proof"
cp "$bend/bin/bend" "$d/.bend/bin/"
cp "$bend/bend2/"{base.bend,bendtt.lean} "$d/.bend/bend2/"
cp "$src/"{contact,contact_spec}.bend "$e/witnesses.bend" "$d/witness/"
cp "$src/"contact*.bend verification/first-contact/*.bend "$d/proof/"
(
  cd "$d"
  export HOME="$d" BEND_HOME="$d/.bend" BEND_NO_TELEMETRY=1
  run() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
  run .bend/bin/bend witness/witnesses.bend --verdict | grep -Fx 'ALL PROOFS CHECK'
  run .bend/bin/bend witness/witnesses.bend -o witnesses.bendtt
  run .bend/bin/bend proof/proof.bend -o proof.bendtt
  run python3 -IB "$e/fields.py" .bend/bendtt/*/bendtt witnesses.bendtt proof.bendtt | cmp - "$e/fields.txt"
)
```
