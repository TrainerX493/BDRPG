# Map List replay inputs

The [R1 implementation replay](replay/README.md) and [R1b correction replay](replay-r1b/README.md) record the failing behavior on the base, the fix and the independent negative controls. Some patch and probe files contain whitespace required for exact replay. They are stored as Base64 without changing the source inputs.

Set `DEST` to an empty, private scratch directory outside the checkout. Run from this directory:

```sh
(
set -eC
: "${DEST:?Set DEST to an empty scratch directory}"
test -d "$DEST"
mkdir "$DEST/mutations"
packet=replay-r1b  # Use replay for the original change instead.
for input in "$packet"/* "$packet"/mutations/*; do
  test -f "$input" || continue
  name=${input#"$packet"/}
  case "$name" in
    *.b64) base64 -d "$input" > "$DEST/${name%.b64}" ;;
    *) cat "$input" > "$DEST/$name" ;;
  esac
done
cd "$DEST"
sha256sum -c SHA256SUMS
)
```

Follow the extracted `README.md` on disposable source copies. [R1 independent controls](reviewer/README.md) reproduce the blocker. The [native pointer check](pointer.txt) is separate from the naming replay.
