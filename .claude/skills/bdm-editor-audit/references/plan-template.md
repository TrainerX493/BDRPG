# Audit proposal (not a competing roadmap)

- Revision, scope, date and environment; read-only or executed evidence clearly labeled.
- Summary and verified headline findings; limitations and blocked checks.
- Current milestone readiness: NOW counts, known blockers, acceptance evidence. LATER and UNSET separately; exclusions with reasons.
- Prioritized proposals: `finding | existing issue or proposed ticket | expectation/phase | kind | owner/dependency | work | acceptance evidence | size S/M/L`.
- Ordering: prerequisites and dependencies before implementation; independent lanes only when file ownership/contracts are disjoint.
- Owner decisions: concrete alternatives, consequence, recommended choice. No silent requirement change.
- Every visible change has matched capture/interaction evidence if possible. Logic and persistence use executed regression/round-trip tests; performance uses real repeated samples; proof claims require checker results. Optional toggles only for optional behavior, never core invariants.
- Manager approval and independent review still required; no issue creation, closure, commits or merges from an audit alone.
