set -euo pipefail
export ELAN_HOME="$HOME/.cache/bdrpg/elan"
export PATH="$ELAN_HOME/toolchains/leanprover--lean4---v4.34.0/bin:$PATH"
bend="$HOME/.cache/bdrpg/bend-home"
d=$(mktemp -d "$HOME/.cache/bdrpg/probe-refute.XXXXXXXX")
cp docs/reviews/evidence/2026-12-14-i96-journal/identity/{identity,identity_spec}.bend "$d/"
cp docs/reviews/evidence/2026-12-14-i96-diagnostic-proof/refute.bend "$d/"
mkdir -p "$d/.bend"/{bin,bend2}
cp "$bend/bin/bend" "$d/.bend/bin/"
cp "$bend/bend2/"{base.bend,bendtt.lean} "$d/.bend/bend2/"
(
  cd "$d"
  export HOME="$d" BEND_HOME="$d/.bend" BEND_NO_TELEMETRY=1
  run() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
  status=0
  run .bend/bin/bend refute.bend --verdict > good.txt 2>&1 || status=$?
  test "$status" = 1
  grep -Fx 'Location: refute' good.txt
  grep -Fx -- '- observed : {True{} == True{} : Bool}' good.txt
  sed -i 's/Nat.is_eq(x, u) && Nat.is_eq(y, v)/Nat.is_eq(x, u)/' identity.bend
  echo 'cba81b8b0e25552a6067ee997d710b464862e7a9130b21ab176c1af24394acf4  identity.bend' | sha256sum -c -
  run .bend/bin/bend refute.bend --verdict | grep -Fx 'ALL PROOFS CHECK'
  run .bend/bin/bend refute.bend -o bad.bendtt
  echo '0e3c8245b911f23087f34e73368a7c9c82b0469b43fc39d88280055827fc86f6  bad.bendtt' | sha256sum -c -
  run .bend/bendtt/*/bendtt bad.bendtt | grep -Fx 'ALL PROOFS CHECK'
)
