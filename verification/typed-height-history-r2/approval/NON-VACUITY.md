# Paper observations and distinguishing failures

These are source-derived expectations for the models. They were not executed and are not proof terms, test inputs, or editor procedures.

## One admitted mixed-history witness

Use two distinct symbolic maps with 2,200 mm doors and 3,000 mm initial heights. The independent allowed sets can be A = {3,000, 3,375, 3,860} and B = {3,000, 3,550}. The seeds are fresh and B is the known current map at the start. All these values are admitted independently of the outcomes. Labels below are map and local issuance index, not raw model labels.

| Model prefix | Required visible model distinction |
| --- | --- |
| B changes to 3,550 mm and undoes; known Open A; A changes to 3,375 mm and undoes | Current A0 and B0 are 3,000 mm. A's future connects A0 to A1 at 3,375 mm; B's future connects B0 to B1 at 3,550 mm. |
| A has a delivered valid equal-height request | The terminal result is unchanged for A. Both future edges survive, neither issuance ledger grows, and B is unchanged. This is an already-delivered command, not U2's disabled widget. |
| A changes to 3,860 mm | A2 is fresh even though A was displaying A0. A1 is discarded from Redo but stays issued. A's past has the edge A0 to A2, A's future is empty, and B's future still points to B1. |
| Ordinary Undo then Redo on A | The final current label is that same A2, not newly minted. B0 and B1 remain unchanged, and both ledgers still contain their previously issued identities. |

Admission sees only the fixed seed, permitted sets, known Open and typed current-map requests. This witness includes a valid equal result and several real model changes. It prevents interpreting the scope as only no-ops or an empty tape.

## Distinct model misreadings that would disagree

- **Wrong reported owner or commit owner:** A report for the peer is not the expected target readback. A Changed report and a commit with different owners cannot form a complete composed observation, even if their heights match. This concerns the modeled report/book, not destination-use counts.
- **Equal clears a future:** The height and label can stay A0, yet removing A1 from the future changes its edge list and Redo availability at the equal row.
- **Fresh label derived only from restored current:** Reusing A1 on the later change can give the right heights and history sizes, but it fails the actual ledger extension and the required A2 restoration.
- **Evict the wrong edge:** On a fresh single map, 51 ordinary Changed edits can alternate two different allowed heights. The oldest retained endpoint is A1, not A0 or A2, and there are exactly 50 past edges. A0 remains issued. Keeping too many steps, replacing the oldest retained identity, or dropping its issuance are different observations.
- **Same absence:** Missing a row or a required result is not agreement. The root requires two complete ordered observations; it does not compare optional failures as equal.

The operands share data shapes and a label-position projection, not a height transition or a resulting history. These are paper observations for static review, not proof or test results.
