# Migration backup without hard links · 2026-12-06

These files show what a cardinal v1→v2 migration save does on a filesystem that refuses hard links, before (`eea638b`) and after the #13 fallback. They are evidence, not part of the build.

`nolinkfs.c` is a FUSE 3 passthrough that refuses `link(2)` with `EPERM`, as the Linux VFS does for vfat and exfat. It passes `renameat2` flags through, as vfat, exfat and CIFS accept `RENAME_NOREPLACE`. It doesn't implement `mknod`. `probe.rs` saves the cardinal v1 fixture twice and lists the directory after each save. Before the second save it restores the original manifest, so the second save meets an existing, identical backup.

## Running

`fusermount3` mounts it without root; it needs the libfuse 3 headers. Recorded on Linux 7.3.6 with fuse3 3.18.3; `356d048` is the fix.

```sh
cc -O2 -o nolinkfs nolinkfs.c $(pkg-config --cflags --libs fuse3)
mkdir backing mnt && ./nolinkfs backing mnt
M=$PWD/mnt
for rev in eea638b 356d048; do
  mkdir -p /tmp/p/$rev && (cd "$(git rev-parse --show-toplevel)" && git archive $rev) | tar -x -C /tmp/p/$rev
  mkdir -p /tmp/p/$rev/examples && cp probe.rs /tmp/p/$rev/examples/
  (cd /tmp/p/$rev && CARGO_TARGET_DIR=/tmp/p/$rev/target cargo run --offline --example probe -- "$M/probe" fixtures/cardinal-project-v1.json)
done
fusermount3 -u mnt
```

`TestDir` honors `TMPDIR`, so `TMPDIR=$PWD/mnt cargo test --offline --lib --test project --test storage` runs the persistence suite on the mount.

## Results

Before, both saves fail with `BeforeReplace(PermissionDenied)` (`EPERM`). The directory holds only the untouched `project.json`, so the project can never migrate there:

```
save 1: Err(BeforeReplace(Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }))
  files: ["project.json"]
  manifest unchanged: true
save 2: Err(BeforeReplace(Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }))
  files: ["project.json"]
  manifest unchanged: true
```

After, the first save publishes the backup and the migrated manifest; the second save accepts the identical backup:

```
save 1: Ok(())
  files: ["project.json", "project.pre-v2.json"]
  manifest unchanged: false
  backup equals original: true
  restored original manifest for a retry
save 2: Ok(())
  files: ["project.json", "project.pre-v2.json"]
  manifest unchanged: false
  backup equals original: true
```

On the mount, `eea638b` fails `literal_v1_preserves_topology_and_backs_up_before_migration` and `positional_v1_opens_backs_up_and_saves_in_named_form` with the same `EPERM`. With the fallback they pass, including the refusal of a different existing backup. Both revisions fail `symlink_and_fifo_manifests_are_rejected_without_waiting_for_a_writer` because `nolinkfs` can't create a FIFO.
