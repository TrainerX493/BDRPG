# Independent R1b session-edge input

Restore the exact reviewer source and instructions in an empty scratch directory outside the repository. With `DEST` set to that directory, run:

```sh
(
set -eC
: "${DEST:?Set DEST to an empty scratch directory}"
test -d "$DEST"
cat README.original.md > "$DEST/README.md"
cat SHA256SUMS > "$DEST/SHA256SUMS"
base64 -d session-edges.rs.b64 > "$DEST/session-edges.rs"
cd "$DEST"
sha256sum -c SHA256SUMS
)
```

Then follow the extracted `README.md`. The source was encoded to retain its exact trailing whitespace; no assertions or behavior changed.
