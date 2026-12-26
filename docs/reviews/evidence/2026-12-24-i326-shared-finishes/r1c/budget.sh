#!/usr/bin/env bash
set -euo pipefail
# Rebuild the review probe from the original counting allocator and #49 fixture.
out=${1:?pass an empty src/bin directory in a disposable package}
{
echo '#![allow(dead_code)]'
sed '/^fn main(/,$d' examples/history_cost.rs
sed '/^fn main(/,$d; s/    Dungeon::from_records(\&r).unwrap()/    let m = Dungeon::from_records(\&r).unwrap(); if std::env::var_os("PAINTED").is_some() {let paint: Vec<_>=m.floors().keys().map(|\&id|Edit::PaintFinish(id,bdrpg::dungeon::Finish::Step)).collect();m.edited(\&paint).unwrap()} else {m}/' docs/reviews/evidence/2026-12-14-i49-tabs/sharing/own.rs
cat <<'RS'
fn main() {
 let mut p=Project::default();
 let id=p.add_map("A".into(),Dungeon::default()).unwrap();
 let fixed=release(&mut p,id);
 for n in [1,4,8] {check("row",true,n,fixed);}
 check("row",false,8,fixed);
}
RS
} > "$out/budget.rs"
sed 's/;m.edited(\&paint).unwrap()/;Dungeon::from_records(\&m.edited(\&paint).unwrap().records()).unwrap()/' "$out/budget.rs" > "$out/reopened.rs"
