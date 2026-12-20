#!/usr/bin/env python3
"""Assemble one pinned replay source copy from local Git objects. No builds."""

import argparse
import hashlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile

RED = "f3e7440704633457519941d8b7ed120580c52d90"
GREEN = "04afbf5800e8213d22d9a7275468501c2b81dc61"
SHA = {
    RED: "0a82b66b4865e9432e9f1431b27f944f7d8471c08d4248110b01bbe38aebebc2",
    GREEN: "e0013f4c923b5263a484c51a1cfc5e82da088bad5f5a96ae1d80cb526b89018e",
}
MODES = {
    "red": (RED, ("r2c-split.rs",)),
    "red-timing": (RED, ("timing.rs",)),
    "red-stock": (RED, ()),
    "green": (GREEN, ("r2c-split.rs", "extended-b.rs", "additional-b.rs", "timing.rs")),
    "green-stock": (GREEN, ()),
}
FIXTURE = Path("fixtures/door_and_shortcut.rs")
# Stored files omit trailing blanks for patch hygiene. Restore exactly these
# bytes before checking the historical source or passing a diff to Git.
ORIGINAL = {
    "r2c-split.rs": ("ee190bad3d8269eea58c0aba5467fdc5d7691e272bf1a94bfd9655b8fcf191fa", {188: 4, 217: 1}),
    "extended-b.rs": ("9abdcbdc46bcf36d85692d8347e2f2c5e15429dd7f4d78ac1d68712285554633", {}),
    "additional-b.rs": ("54dbe00a442783d379b096a2bcf529519adf902ed34488dddb61abb3d532aa89", {}),
    "timing.rs": ("9dbb7bf2429e614f45404873704dcafd880525ee8a767be017647c14a5e4fd7f", {}),
    "tests-only.patch": ("384d584fe8a3609146b7893d525474b196f4fc2a1d11ef981baffed8eca5d7ad", {8: 1}),
    "mutations/caret.patch": ("f04a2406f5cf0661d2c2ca6509f658515a1662d5d6a058a10f9c3a7482d4a653", {}),
    "mutations/discard.patch": ("72cd8535aef26323c1dc1a8cfd53666795e0edf997925232807e253a2f6de7a5", {12: 1}),
    "mutations/fallback.patch": ("9c17457bd76d85442e60dfff125a73d562ccc554a01c946a6ec9c703cec112f3", {10: 1}),
    "mutations/foreign.patch": ("29156a201f0c1496eb23517d5faeb78c06f6a704b7f5772e642d5f6ed69e0539", {}),
    "mutations/hint.patch": ("2d9d20da154f7830918a2a021b16074fe9d8e98de8049b08279406b19d7cac96", {}),
    "mutations/ownership.patch": ("47f4189804b38467254ea610d7c28bff336706ea4aea34d1d38c26df9ec0b31f", {}),
    "mutations/release.patch": ("95a70d087706e5d49ffa165e0c8ae3a56d0eb18b5fafd58b06770a2ae7aaaf13", {4: 1}),
    "mutations/undo.patch": ("bc043740d1c0f90f74c84ef75f1d081c711164202486b936515bf4c31aa24ca7", {4: 1}),
}


def payload(name):
    expected, blanks = ORIGINAL[name]
    lines = (Path(__file__).resolve().parent / name).read_bytes().splitlines(keepends=True)
    for number, spaces in blanks.items():
        i = number - 1
        if i == len(lines):  # discarded final blank context line
            lines.append(b"\n")
        lines[i] = lines[i].removesuffix(b"\n") + b" " * spaces + b"\n"
    data = b"".join(lines)
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"unexpected restored bytes: {name}")
    return data


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--restore" and sys.argv[2] in ORIGINAL:
        sys.stdout.buffer.write(payload(sys.argv[2]))
        return

    cli = argparse.ArgumentParser(
        description=__doc__,
        epilog="Use --restore NAME to print a checksum-verified historical test file or patch.",
    )
    cli.add_argument("mode", choices=MODES)
    cli.add_argument("repository", type=Path)
    cli.add_argument("output", type=Path, help="new directory outside the source checkout")
    args = cli.parse_args()

    git = ["git", "--no-optional-locks", "-C", str(args.repository.resolve())]
    repo = Path(subprocess.check_output([*git, "rev-parse", "--show-toplevel"], text=True).strip())
    out = args.output.resolve()
    if out.is_relative_to(repo) or out.exists() or args.output.is_symlink():
        cli.error("output must be new and outside the source checkout")

    pin, probes = MODES[args.mode]
    archive = subprocess.check_output([
        *git, "archive", "--format=tar", pin,
        "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
        "src", "crates/editor-model/Cargo.toml", "crates/editor-model/src",
        "desktop/Cargo.toml", "desktop/Cargo.lock", "desktop/build.rs", "desktop/src",
        str(FIXTURE),
    ])
    out.mkdir(mode=0o700)
    source = out / "source"
    source.mkdir()
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(source, filter="data")

    inv = source / "desktop/src/workspace/inventory.rs"
    original = inv.read_bytes()
    if hashlib.sha256(original).hexdigest() != SHA[pin]:
        cli.error("unexpected pinned inventory contents")
    if probes:
        body, sep, end = original.rpartition(b"\n}")
        if not sep or end.strip() or b"mod probe91" in body:
            cli.error("expected the original inventory test module as the last item")
        inserted = b"".join(b"\n" + payload(name) for name in probes)
        inv.write_bytes(body + inserted + sep + end)
    if "r2c-split.rs" in probes:
        # Keep the original reviewer's relative include and the normal fixture location.
        (out / FIXTURE.parent).mkdir()
        shutil.copyfile(source / FIXTURE, out / FIXTURE)

    print(f"{pin} {source}")


if __name__ == "__main__":
    main()
