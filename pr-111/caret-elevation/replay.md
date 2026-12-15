# Replay: exact elevation selection and caret

On stock R1h, at both 1280×720/1× and 1366×768/1.5×, use the
[synthetic empty v2 lane](../replay-fixture/legacy-lane/project.json)
in Manual view (0.5,−0.5), zoom 56. Fresh test instances are unsaved and
isolated. Focus the elevation field, but do not confirm with Enter in
any of the sequences below. The next real Floor or Contiguous Fill press
is the check; inspect the resulting ID and authored elevation.

1. From a fresh field displaying 0.0, focus it, press Down, then type 1.
   No Ctrl+A or Enter in this case. Paint (0,0); #1 is at 1.0, not 11.0.
2. Type 9.9 in the focused field, then Up, Backspace, 4 with short pauses.
   The draft visibly reads 10.4. Paint (0,−1); #2 is at 10.4.
3. In the separate selection control, type 3, then Ctrl+A, Up, 6; the
   following Floor authors 6.0. From draft 9.9, Ctrl+A, Up, 1 instead
   authors 1.0. The focused widget can show literal “6” or “1”; the
   Inspector reports the actual stored elevation. Undo and redo test
   those authored states, not just the text field.
4. In the disposable [−0.6 ring](../replay-fixture/ring/project.json),
   choose Contiguous Fill, focus 0.0, select it, press Down, and type
   −0.6. The next center press adds #9 at (0,0), −0.6, retaining the
   original ring. No Enter. The plain −0.5 then Down Fill is a separate
   positive control, not a historical native R1d Fill pair.

See [native pairs](report.html), [direct field reads](numeric-visual-receipt.json)
and, where filenames are byte-identical, [control aliases](control-aliases.md).
The saved images show actual native results. They do not claim a
deterministic same-update keyboard timeline or test native Tab.
