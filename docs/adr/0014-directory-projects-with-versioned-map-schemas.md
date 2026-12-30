# Projects are human-readable, versioned directories

A **Project** is a directory whose `project.json` holds a format marker, one project version and its maps. Saving publishes a complete manifest by atomic replacement. Unknown optional metadata is preserved. Unknown required fields and unsupported versions are rejected (Master §12). Any migration keeps every **Persistent Identity**.

## Consequences

One number covers the whole file, so an unsupported project is recognized before its maps are read. Saving over the open project detects a change made outside the editor and refuses it; saving into another folder is last-writer-wins. Autosave and recovery snapshots are separate, later work.

## Amendment, 2026-12-23 (#286)

Maps used to declare their own schema version (cardinal v1 to v3) inside project version 1. Each supported older version was migrated on open, with a create-only backup before the first save over a v1 map. The owner chose one clean format instead: version 2 replaces all of these, projects in the earlier ones no longer open, and there is no migration. See [DATA-MODEL](../DATA-MODEL.md#native-project-format).

## Amendment, 2026-12-24 (#163)

Saving into another folder is no longer last-writer-wins. Save As replaces only what the user agreed to replace: if that changed since the question, or something appeared where there was nothing, it writes nothing and asks again about what is there now. On Linux, New project and Save As take the same folder lock as Save, so two saves can't overwrite each other unnoticed; macOS and Windows take no lock. A program that ignores the lock, such as Save As in an older editor, can still change an existing project file unnoticed in the instant after the last check. One that creates the file in that instant keeps it, on Linux file systems that can refuse to replace a file in the rename. See [DATA-MODEL](../DATA-MODEL.md#saving).

## Amendment, 2026-12-30 (#167)

Native project version 3 replaces version 2. All Walls are saved Boundary records regardless of how the floor brush placed them; an explicit Opening and an absent side remain distinct. Auto Wall is a future floor-paint/removal preference, not a load/compile instruction. Earlier v1/v2 maps are refused unchanged, without a converter (owner [decision](https://github.com/TrainerX493/BDRPG/issues/167#issuecomment-8230870299)). The native sample is authored again in the supported format; Browser Workshop history is unchanged.
