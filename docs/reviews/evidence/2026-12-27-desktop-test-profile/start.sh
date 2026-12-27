source slot.sh
test "$(git -C "$WT-A" ls-remote origin refs/heads/master | cut -f1)" = "820464361b12afaa02ce9c1643847831160bc22f"
cd "$WT-A/desktop"
test -x "$RUSTUP_HOME/toolchains/$pin-x86_64-unknown-linux-gnu/bin/rustc"
test -x "$RUSTUP_HOME/toolchains/$pin-x86_64-unknown-linux-gnu/bin/cargo"
date -u > "$SLOT/start"
python3 -c 'import time;print(time.monotonic())' > "$SLOT/clock"
guarded rustup run "$pin" rustc --version | grep '1.100.1'
guarded rustup run "$pin" cargo --version|grep '1.100.1'
uname -sr; free -h; df -h "$SLOT"; grep 'model name' /proc/cpuinfo|head -1 || true
pair A-prep
pair A-list
