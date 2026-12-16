#!/usr/bin/env python3
"""Prepare one disposable R2e synthetic replay from the pinned local Git objects."""

import argparse
import hashlib
import io
from pathlib import Path
import runpy
import subprocess
import tarfile

RED = "04afbf5800e8213d22d9a7275468501c2b81dc61"
GREEN = "63e97078aa9e416ff2c55d67b838dc15b0f68547"
INVENTORY = "desktop/src/workspace/inventory.rs"
SHA = {
    RED: "e0013f4c923b5263a484c51a1cfc5e82da088bad5f5a96ae1d80cb526b89018e",
    GREEN: "e8557de25f75c2daa81dc4ff9970ec54196404bba8e16c6c80c92d3551c59def",
}
BUNDLE = Path(__file__).resolve().parent


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("mode", choices=("red", "timing-red", "green", "mutant"))
    cli.add_argument("repo", type=Path)
    cli.add_argument("output", type=Path)
    cli.add_argument("--mutation")
    args = cli.parse_args()
    specs = runpy.run_path(str(BUNDLE / "mutations.py"))
    if args.mode == "mutant":
        if args.mutation not in specs["MUTATIONS"]:
            cli.error(f"choose --mutation from {', '.join(specs['MUTATIONS'])}")
    elif args.mutation is not None:
        cli.error("--mutation requires mutant mode")

    git = ["git", "--no-optional-locks", "-C", str(args.repo.resolve())]
    repo = Path(subprocess.check_output([*git, "rev-parse", "--show-toplevel"], text=True).strip())
    out = args.output.resolve()
    if out.is_relative_to(repo) or out.exists() or args.output.is_symlink():
        cli.error("output must be new and outside the checkout")
    pin = RED if args.mode in ("red", "timing-red") else GREEN
    data = subprocess.check_output([
        *git, "archive", "--format=tar", pin, "desktop", "src", "crates",
        "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "fixtures",
    ])
    out.mkdir(mode=0o700)
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        tar.extractall(out, filter="data")
    inv = out / INVENTORY
    original = inv.read_bytes()
    if hashlib.sha256(original).hexdigest() != SHA[pin]:
        cli.error("the extracted source is not from the pinned inventory")
    if args.mode == "mutant":
        inv.write_text(specs["mutate"](original.decode(), args.mutation))
        return

    tests = []
    if args.mode == "red":
        # Backport only the three new focused tests and their helpers.
        corrected = subprocess.check_output([*git, "show", f"{GREEN}:{INVENTORY}"])
        marker = b"\n    type FindHarness = Harness<'static, Editor>;"
        if corrected.count(marker) != 1:
            cli.error("could not isolate the new tests")
        tests.append(corrected[corrected.index(marker):corrected.rfind(b"\n}")])
        tests.append((BUNDLE / "replay.rs").read_bytes())
    elif args.mode == "timing-red":
        tests.append((BUNDLE / "timing.rs").read_bytes())
    else:
        tests.extend((BUNDLE / name).read_bytes()
                     for name in ("replay.rs", "controls.rs", "dense.rs", "timing.rs"))
    start, sep, tail = original.rpartition(b"\n}")
    if not sep or tail.strip():
        cli.error("expected the inventory test module at the end of the file")
    inv.write_bytes(start + b"\n" + b"\n".join(tests) + sep + tail)


if __name__ == "__main__":
    main()
