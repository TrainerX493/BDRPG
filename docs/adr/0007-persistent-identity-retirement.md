# Deleted or abandoned identities are not recycled

Every authored element has a typed, map-local **Persistent Identity** in its own namespace: floors and nodes, boundaries, authored links, surfaces and anchors. **Maps** have project-level IDs. Each namespace keeps a committed high-water mark, and a create command must use an ID above it. That provides **Identity Retirement**: an ID stays retired after deletion, across an abandoned undo branch, after a rejected **Transaction**, and after save and reload. Undo restores geometry but carries the marks forward. Retirement had to be permanent before cross-map references, **Prefab Instances** and **Event Links** could point at elements safely.

## Considered Options

- **Reuse IDs after deletion.** This was the earlier behavior (audit A06). It was rejected because a stale external reference could silently bind to a new element.
- **Kernel-only allocation.** Not adopted in this slice. Callers still supply IDs, which legacy imports and fixtures use to keep their recorded IDs. The kernel validates every ID against the marks and offers the next free one. Whether the editor allocates exclusively remains open.
