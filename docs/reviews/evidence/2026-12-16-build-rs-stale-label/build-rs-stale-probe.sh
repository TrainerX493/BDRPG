#!/bin/sh
# Reproduces a stale BDRPG_COMMIT (and a stale binary) when two worktrees share one CARGO_TARGET_DIR.
# Usage: build-rs-stale-probe.sh BDRPG_CHECKOUT EMPTY_DIR
set -e
SRC=$1; P=$2
mkdir -p "$P/repo/desktop/src"; cd "$P/repo"; git init -q
git config user.email probe@example.invalid; git config user.name probe
cp "$SRC/desktop/build.rs" desktop/build.rs; cp "$SRC/rust-toolchain.toml" .
printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n' > desktop/Cargo.toml
echo 'fn main(){ println!("{} {} msg=A", env!("BDRPG_COMMIT"), env!("BDRPG_DIRTY")); }' > desktop/src/main.rs
# build.rs watches these paths; a missing one makes cargo rerun it every time.
mkdir -p src crates/editor-model/src; echo x > src/x; echo x > crates/editor-model/src/x
echo '#' > Cargo.toml; echo '#' > Cargo.lock; echo '#' > crates/editor-model/Cargo.toml
(cd desktop && cargo generate-lockfile -q --offline)
git add -A; git commit -qm A; A=$(git rev-parse HEAD)
sed -i 's/msg=A/msg=B/' desktop/src/main.rs; git commit -qam B; B=$(git rev-parse HEAD)
echo "A=$A B=$B"
git worktree add -q --detach "$P/wa" "$A"; git worktree add -q --detach "$P/wb" "$B"
sleep 1.1
export CARGO_TARGET_DIR="$P/target"
(cd "$P/wa/desktop" && cargo build -q --locked --offline && printf 'wa: ' && "$P/target/debug/probe")
sleep 1.1
(cd "$P/wb/desktop" && cargo build -q --locked --offline && printf 'wb: ' && "$P/target/debug/probe")
