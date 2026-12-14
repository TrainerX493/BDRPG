# Walk under a bridge and back over it

[PR #90](https://github.com/TrainerX493/BDRPG/pull/90) adds Culvert Crossing, a small original map where Tile Space #135 sits directly above #35. A recorded tour walks under the deck, climbs the stair and crosses back over the same cell. Tests cover distinct IDs, save and reload, the walk trace and too-low clearance. Lantern Abbey, the editor and the renderer are unchanged.

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/90#issuecomment-7689916751) | `065f8db` | Pass with follow-ups. L1: the chart embed in the PR body did not render. L2: no `Closes` or model line. S1: the clearance verdict depended on the deck's generated side wall. S2: TEST-PLAN row. S3: evidence build provenance. |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/90#issuecomment-7690141037) | `fb846e7` | Pass with follow-ups. L1, L2 and S1 resolved; S2 and S3 accepted. N1: the body's evidence link still pointed at `065f8db`. S4: record the responses in the thread. |

## Responses

- **L1:** The SVG embed was rewritten into inert text each time the body was saved, so the body names the chart in the pinned evidence files and keeps the measurement table.
- **L2:** No issue exists; the owner asked for this directly, and the body says so. The model is named in each commit's Co-Authored-By trailer.
- **S1:** `without_side_walls_the_deck_slab_alone_blocks_a_walker_too_tall_for_it` checks the slab itself with generated walls off. R1b's probes show it catches a slab-only regression the first test missed.
- **S2:** Deferred to integration. The lead updates the "T4, T6 subsets" row of `docs/TEST-PLAN.md`, which still says disk persistence and a rendered bridge are pending.
- **S3:** No change. Map, tour, kernel and editor are unchanged since the recording, and both reviews re-recorded byte-identical traces and MP4s.
- **N1:** The body's repository links now point at the final head.
- **S4:** The responses are in the PR thread and here.

Evidence: [docs/reviews/evidence/2026-12-14-bridge-route](evidence/2026-12-14-bridge-route/README.md) and the [pinned PR evidence](https://github.com/TrainerX493/BDRPG/tree/4efbd7bd4a81aebef9166332f78ddfe6a04038c7/branch-demo-walk-under-bridge). There are no open findings at Medium or higher. The PR is left as a draft for the owner.
