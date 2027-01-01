# One wall type · #167

| Review | Revision | Verdict |
|---|---|---|
| [Second Lead, R1 and R1b](https://github.com/TrainerX493/BDRPG/pull/422#issuecomment-8233517762), source only | `afdac204`, `c0c78175` | PASS |
| [Second Lead, the owner's three answers](https://github.com/TrainerX493/BDRPG/pull/422#issuecomment-8237392961), source only | `c276e8ba` | PASS |
| [Independent review of the whole change](https://github.com/TrainerX493/BDRPG/pull/422#issuecomment-8268525192), with the work around the signed laws | `33690abc` | PASS WITH FOLLOW-UPS |
| [Second Lead, the work after `c276e8ba`](https://github.com/TrainerX493/BDRPG/pull/422#issuecomment-8268641957), source only | `fc32878e` | PASS WITH FOLLOW-UPS |

The independent reviewer wrote the wall rule again from the agreed contract and compared it with the editor's session on 12,000 random maps with 277,432 steps: no difference. All 14 recorded Bend answers were made again and are the same, the proofs of MH1, ID1 and SM1 check, and the hashes in the owner's signatures match the files. It found no fault in the production code.

| Finding | What was done |
|---|---|
| M1: UI.md and the test plan said that only projects from before #286 don't open | They name both older versions, and an editor for each |
| M2: ID1's page didn't say that Floor and a Fill of a pocket open walls | It does now, and its pin is renewed. The law and its signed files are unchanged |
| L1: the random maps of the door test had lost their outer walls | They have them again, as records. The test's five numbers are the same |
| L2: the glossary still had generated walls and overrides | Taken out |
| L3: a page said 30 mixed histories, and there are 90 | Corrected |
| L4: the contract promised a hint for Erase when the numbers run out | The contract says what the editor does: the square is dimmer, and the status bar has the reason after the click |

The Second Lead had one Low finding: a row of the decision register still spoke of generated side walls. It is corrected.

UI.md and the data model also name a Fill that erases. Low fixes need no second look, and the two Medium ones are sentences on pages.

Two things follow from the agreed rule and are easy to meet. Automatic walls are records now, so Cut and Delete with only "Floors" picked ask about the walls that go too. And a piece that is cut out of a room and pasted back stays walled off, because Paste opens nothing.

Evidence: [the breaks of the wall rule](evidence/2026-12-31-i167-wall-rule/README.md).
