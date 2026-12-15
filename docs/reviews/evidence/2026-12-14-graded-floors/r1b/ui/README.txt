Independent PR 111 R1b UI-2 and data controls
b8a474cdf9f19573587e54a246f96527f400d4f3
tree 19919823a18860db8ceb5cfa33133cda61848115
base a553bb85db7043ac52cc24bfbee22d78d5fda7a0

Only disposable synthetic input. Standalone default-feature Linux release (locked offline).
Manual replay: put input/project.json in a new empty scratch folder. Launch that project
with --size 1280x720 --scale 1 --color-elevations on --elevation 0 --view 0.5,-0.5,56
or --size 1366x768 --scale 1.5 with the remaining options unchanged. Start at Floor.
Screen coordinates relative to the editor content. US keyboard. No Enter at any stage.
typed1 (1x) / typed2 (1.5x):
1. Click Elevation (378,34) / (567,51), Ctrl+A, type 5.6. Capture draft. Tap Up once.
2. Capture nudge: observed 0.1, expected 5.7. Click (630,428) / (668,497) to paint (0,0).
3. Refocus Elevation, Ctrl+A, type -1.3. Capture next. Tap Down once.
4. Capture lower: observed 0.0, expected -1.4. Click (630,372) / (668,413) to paint (0,-1).
5. Switch to Outliner and click first cell. Inspect shows #1 at 0.1, #2 at 0, Revision 2.
This is distinct from direct no-arrow click, where the draft is committed correctly.

Numeric tour replay:
Each <name>-project.json is a synthetic project. Copy as project.json in its own
fresh disposable folder; use the editor on it with --size 1366x768 --scale 1
--color-elevations on --tour <name>.json <unused-output-folder>. The sideclear case
uses the same side.json. Trace.jsonl from each tour is supplied as <name>.jsonl.
side at -10.0 has a 3 m generated wall reaching +0.5 m, blocking lateral travel.
sideclear at -12.0 clears the same travel and tests upper stack + side support.
grade includes a flat approach, denied movement, turn, stop, forward and reverse.
source and reopened-first-copy are a separate paired native edit control, not a
request to save or overwrite anything. The CPU comparison uses JSON data only.

Legacy test: compare tapes/standard.jsonl with tapes/insertion.jsonl. Reordering
object keys alone, including nested actor and edge keys, preserves every frame's
parsed fields, array positions and numeric lexemes. See compare.py for the exact
data-only transformation. Independent BLAKE3 of the two LF-terminated streams:
8b5496b09c90c2335dd3ded26dd4116b9e1c2a89871a719f747fd7adc157ce85  standard.jsonl
f0dad301d956ec2014f8d7bf9aa1261229170c145993cc63b1390cf7a52593ab  insertion.jsonl
