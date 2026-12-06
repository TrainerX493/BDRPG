# Projects are human-readable directories with separately versioned map schemas

A **Project** is a directory whose `project.json` holds a format marker, a project version, and maps that each declare their own schema version. Saving publishes a complete manifest by atomic replacement. Unknown optional metadata is preserved. Unknown required fields and unsupported versions are rejected (Master §12). A migration keeps every **Persistent Identity**. Before the first save over an older map version, it publishes the untouched original as a create-only backup.

## Consequences

Each new map schema needs a migration fixture written by hand (see `fixtures/cardinal-project-v1.json`), and readers must accept every supported older version, in both named and positional form. Concurrent saves are last-writer-wins. Autosave, recovery snapshots and conflict detection are separate, later work.
