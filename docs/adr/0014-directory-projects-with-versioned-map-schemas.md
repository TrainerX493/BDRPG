# Projects are human-readable directories with separately versioned map schemas

A **Project** is a directory whose `project.json` holds a format marker, a project version, and maps that each declare their own schema version. Saving publishes a complete manifest by atomic replacement. Unknown optional metadata is preserved. Unknown required fields and unsupported versions are rejected (Master §12). A migration keeps every **Persistent Identity**. Before the first save over an older map version, it publishes the untouched original as a create-only backup.

## Consequences

Each supported older version is read and migrated: the current reader accepts cardinal v1 maps in both named and positional form (see `fixtures/cardinal-project-v1.json`), and [DATA-MODEL](../DATA-MODEL.md) asks that the named form be used for interchange and future migration fixtures. Concurrent saves are last-writer-wins. Autosave, recovery snapshots and conflict detection are separate, later work.
