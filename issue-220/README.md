# #220 bounded Map List delivered-accessibility-address investigation

Exact master `66fd6f011ffc6efc69628b485c4cd560b69f8f79`; [test-only scratch specimen](test-only-specimen.patch) SHA `fb559c46076ff0b8f766055a75f9b17851fc5c6fd5db2d15a728883a8521447e`. No production edit, commit or fix. One actual pinned offline cold release test command with normal one-slot, 4 jobs, 6GiB memory/no swap, no seed or cleanup. [Actual receipt](receipt.json), [exact observed filtered test output excerpt](observed-test-output.txt). Successful new compilation (actual executable fresh=false); terminal actual command101, exactly two named failed assertions and 749 filtered, no compile/setup/fresh positive failures.

| Actual synthetic case | Prior address | Current address | Wrong selection | Correct |
| --- | --- | --- | --- | --- |
| Actual Map List context/Delete removes earlier Court #2; Walk #3 remains | #6493091516244372075 | #6493091516244372075 | MapId(3) | MapId(1) unchanged |
| Actual successful clean Open completion replaces project with same-numbered New Court #2 | #6493091516244372075 | #6493091516244372075 | MapId(2) | MapId(1) unchanged |

The two final assertions ran only after explicit fresh neutral and fresh target address positive clicks and exact authored state checks. Delete survivor records, per-map allocations, current revisions, unsaved status, original project-file bytes, adjacent retained Undo/Redo states, active map and other captured fields were checked after the intended separate Delete. Successful Open completion loaded exactly the expected clean new project (revision0/empty Undo+Redo), old file bytes unchanged; stale and fresh clicks preserved authored state. The neutral selection and subsequent fresh target selection both worked.

This proves already-delivered egui AccessKit Click can select the wrong live Map List inspector row when an old auto-address aliases a different row. Not an OS screen reader delivery/latency test, stale destructive command or wrong active-map Open, nor proof of complete Law1A; private live Project allocator is not independently read beyond per-map allocation and persisted manifest checks. Only targeted test-only synthetic data, actual stdout excerpt and raw checksums published; original logs remain retained for independent inspection. No production behavior change or new signed model.
