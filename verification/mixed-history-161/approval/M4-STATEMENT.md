# #161 candidate M4: two-map typed edits and history

**Proposed, not approved.** A map switch should steer the next typed command. A successful edit should change only the open map and replace only its Redo future. Undo and Redo should bring back the exact retained frame, including its Start and revision.

## Domain

Each run uses one fixed project with two maps and one of two seed profiles:

| Seed | A's flat Tile Spaces | B's flat Tile Spaces |
|---|---|---|
| Disjoint IDs | #7 at (0, 0), #9 at (2, 0) | #16 at (4, 0), #18 at (6, 0) |
| Shared ID | #7 at (0, 0), #18 at (2, 0) | #16 at (4, 0), #18 at (6, 0) |

All floors are at level zero. A begins at Start #7 facing East, with north wall #23 at #7. B begins at Start #16 facing West, with north wall #31 at #16. Each begins with a 3,000 mm wall height, a 2,200 mm door height, one initial frame, and no Undo or Redo. Either map may be open initially in either seed. In the shared seed, A's #18 and B's #18 are different tiles: tile identity is the map plus the numeric ID. All other authored data is carried as a fixed payload for that seed and map. The abstract model compares the payload for equality; it does not derive or verify its Rust representation.

An input tape has 0 to 24 entries, numbered from 1. Each entry is either `Open(A or B)` or a request annotated with its intended map: Wall Height, Set Start, Set Start Facing, Undo, or Redo. Height arguments are 3,000, 3,375, 3,550, 3,860, or 100,001 mm. Set Start and Set Start Facing take the numeric ID of one of the intended map's two tiles in the chosen seed. Set Start Facing also takes one of the four cardinal directions. An ID present in both maps is not ambiguous within the intended map.

Admit a tape when each intended map equals the last preceding Open's map, or the initial open map if no Open precedes it. This uses only the input tape. It never uses a subject's replies, chosen target, history flags, or success to decide admission. Same-value edits, the too-tall height, facing requests for an existing non-Start tile, repeated Open, and exhausted Undo/Redo are all admitted. A mismatch between the intended map and the tape's open-map context is outside this slice, not a silently refused case. No pending, retained, or delayed command is admitted.

## Exact statement

**MixedTypedTwoMapHistory.** For either seed, either initial open map, and every tape admitted for that setup, the abstract subject must produce the independently specified initial observation and exactly one matching observation for each tape entry, in order. Complete one call before interpreting the next; record the actual result and carry the subject's actual resulting state forward. For Open, the subject receives the named map. For any other entry it receives the typed operation and arguments, including the numeric tile ID for a Start operation. It uses its own open map and current state to select the map-local tile and decide what can happen. The expected target annotation and the independently computed result are for comparison only. Neither is fed to the subject, and the tape must not be dispatched in advance.

Each command observation compares the request, the map and operation actually selected, the typed result, and the before and after states. Read these from the subject's own transitions and state, not from the intent annotation. A selected map on a refused call is the context checked, not proof of a write. A state contains the open map and, for **both** maps, the ordered past (oldest first), current frame, ordered future (next first), and Undo/Redo availability. Each retained frame includes the authored payload, wall height, Start tile and facing, frame identity, and displayed revision symbol. There must be an initial observation even for an empty tape. Missing, extra, reordered, or collapsed observations fail, even if the final maps match.

## Independent expected observations

Track each map with its own chronological row of retained frames and a position in that row. Availability means there is a frame before the position for Undo or after it for Redo. The reference selects the target from the initial map and preceding Open entries. It does not ask the subject where a command went or whether it can move.

| Typed command | Expected result and effect |
|---|---|
| Open a known map | Opened. Set the open map to the named map (it may already be open); neither map's history changes. |
| Wall Height | 100,001 mm is refused as out of range. An allowed height equal to the current one is Unchanged; another allowed height changes only the target's height. |
| Set Start | Resolve the ID only in the target map. The current tile is Unchanged and keeps its facing. The other tile changes the Start ID and sets facing North in the same frame. |
| Set Start Facing | Resolve the ID only in the target map. A tile other than that map's current Start is refused as Not Start, with that tile's ID. The current facing is Unchanged; a different facing changes only the direction. |
| Undo or Redo | If the adjacent frame exists, Move to it and restore it exactly, without assigning a new identity or revision. Otherwise report Exhausted. |

A successful new edit reports Changed. Keep the target's retained prefix through its former current frame, append the changed frame, and discard its old future. Assign that frame identity and displayed revision separate symbolic names using its map and the entry number. Initial frames use entry 0. Neither an abandoned symbol nor an existing symbol can be reused for a new frame. A frame name and its revision symbol share an entry number, but a revision symbol is compared with its map. The two seed revisions both have ordinal zero, without being the same revision. Equal raw display numbers across maps are allowed. Raw numbers are not inputs or observations of this contract, and it makes no claim about Rust's numeric allocator or behavior that depends on raw numbers matching. Unchanged, Refused, and Exhausted do not change either map's payload, current frame, retained history, or availability. A typed invocation by itself is not a commit. An edit or history move cannot change the open map or the peer's history. At most 24 edits can commit, so the 50-step cap is not exercised.

## Written witnesses

**Disjoint-ID seed, branch and replay.** Start with A open. Open B, change its height to 3,860, and Undo. Open A, set Start to #9, turn it South, and Undo the turn. Both maps now have Redo. The eighth entry is a valid change to 3,375 on A.

- **Real success:** A is now 3,375 with #9/North and a fresh frame and revision. A's South future is gone. Opening B and using Redo must restore its 3,860 frame with the original revision from entry 2. Returning to A, Undo twice reaches #9/North and then #7/East; Redo twice reaches the same #9/North frame and then the replacement height at its original entry-8 revision. A further Redo is exhausted.
- **Equal and refused alternatives:** Replace the eighth entry with 3,000, 100,001, or a facing request for #7. These return Unchanged, Out of Range, or Not Start respectively. Both original futures remain, including A's actual turn to South.
- **Wrong target:** A subject that performs the eighth entry on B, even if it claims success on A, must disagree on the selected target and on both maps' states. A did not change and B did.
- **Wrong Redo:** A subject that restores A's replacement height and facing but assigns a new revision on Redo fails the revision comparison even if the frame ID and authored data are correct. Resurrecting the abandoned South frame also fails on content and frame identity.
- **Refusal drops history:** On the 100,001 mm alternative, a subject that returns the correct refusal and leaves A at 3,000 but clears either pending future fails on that very row. A subsequent Redo must work at the original label; a reported history flag alone cannot satisfy the statement.
- **Always no-op:** A subject that drops edits already fails at B's valid entry 2. Even one that pretends the eighth edit succeeded fails because the new height and fresh frame are missing and the abandoned future remains.

**Shared-ID seed, same numeric request in both maps.** Start with B open. Entries 1–3 open A, set Start #18, and turn #18 South. Both edits change A; B stays #16/West at its seed revision. Entries 4–6 open B and issue the identical Set Start #18 and Set Start Facing #18 South requests. Both edits now change B, with A still #18/South at its entry-3 revision. Entry 7 turns B's #18 East. It must create a new frame only in B and leave A at #18/South.

- **Global ID lookup:** A resolver that always assigns numeric #18 to one map cannot produce both sets of successful local edits. A resolver that rejects shared #18 as ambiguous also fails, even if it leaves both maps intact. Both IDs are valid in their respective open maps.
- **Wrong-map commit with a valid local tile:** A subject correct through entry 6 could send entry 7 to A. That is a real South-to-East change in A, not just an invalid argument. The selected map and both maps' states disagree with the expected row, even if the subject reports a successful change on B.

These are paper controls, not executed countermodels or reproductions.

## Evidence and next decision

#183 signed only the pure, already-bound Wall Height component. #193 compared public Rust readbacks in 24 particular episodes with disjoint tile IDs. It did not exercise the added shared-ID seed. M4 proposes a guarantee about the actual target and complete retained histories for every admitted typed tape in this fixed domain, including mixed height and Start edits around map switches, refusals and replays. It would compare two abstract machines, not Rust private state. It does not cover arbitrary editor interleavings, diagnostics, ID allocation, cap eviction, or persistence.

The feedback here is just that a completed Open changes the context of the next already-typed request, and a completed edit changes the state the next request sees. Where an event comes from, who owns or authorizes it, whether a delayed request still applies to the same document/map/revision, and whether real routing observes the right execution feedback remain separate work under #160/#97.

No decision has been made on M4. The next decision, after fresh independent review, is whether to approve this exact scope and provenance as the basis for formal preparation. A later formal declaration, its independently defined subject, and its full semantic dependency and toolchain pins need their own exact review and owner approval before proof implementation. Neither approval is signing, Rust proof, or closure of #161.
