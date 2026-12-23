# Projects are human-readable, versioned directories

A **Project** is a directory whose `project.json` holds a format marker, one project version and its maps. Saving publishes a complete manifest by atomic replacement. Unknown optional metadata is preserved. Unknown required fields and unsupported versions are rejected (Master §12). Any migration keeps every **Persistent Identity**.

## Consequences

One number covers the whole file, so an unsupported project is recognized before anything else in it is read. Saving over the open project detects a change made outside the editor and refuses it; saving into another folder is last-writer-wins. Autosave and recovery snapshots are separate, later work.

## Amendment, 2026-12-23 (#286)

Maps used to declare their own schema version (cardinal v1 to v3) inside project version 1. Each supported older version was migrated on open, with a create-only backup before the first save over a v1 map. The owner chose one clean format instead: version 2 replaces all of these, projects in the earlier ones no longer open, and there is no migration. See [DATA-MODEL](../DATA-MODEL.md#native-project-format).
