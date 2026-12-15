set -euo pipefail
umask 077
git diff --check a553bb85
test "$(git rev-parse HEAD)" = 73958d1ac9c7d2cc64c04b100cf22e28165a8de9
test "$(git rev-parse HEAD^{tree})" = a9f3835f00066bd7c50b2553aaae4805c2b273a4
test -z "$(git status --porcelain)"
run() { echo "$@"; "$@"; }
run tools/verify.sh
run cargo fmt --manifest-path desktop/Cargo.toml -- --check
run cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
run cargo test --manifest-path desktop/Cargo.toml --locked --offline
run cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
run tools/verify-desktop.sh
sha256sum desktop/target/release/bdrpg-editor
test -z "$(git status --porcelain)"
echo 'R1d: stock checks passed'
