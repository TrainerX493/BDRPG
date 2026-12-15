# View bands and new-floor default

At both native scales view 1 includes exact 0.5–1.4 and keeps 0.4 and 1.5
muted. Check the same authored stack with brush 0.5: the active 1.4 ID picks
first, then existing cycling, with exact height and deterministic lower-tie
controls. Frame changes the view but not the selected ID or map.

The global “Smooth for new floors” control is shared by Floor and Fill across
bands/maps. Off is the default and Wall lacks the option. Toggle it and use
the next ordinary Floor or Fill, then Inspect the actual new ID. An existing
ID is not rewritten or affected by a preference change; one Undo/Redo both
restores the new tile and its requested local preference. The fresh launch
of the unchanged source shows the default off. This particular sequence
manually switched the mode off before relaunch, so it does not by itself
establish an on-to-off transition. Persisted per-ID choices and the
on-to-reopen-off case are separate independent storage checks. Each
edited view/brush session here is disposable and unsaved. Download this
whole report folder for its relative links.
