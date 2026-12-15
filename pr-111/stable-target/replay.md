# Replay: first press on the displayed square

Each before panel here is the independent native R1f release, and each after
panel is from the stock R1h executable. All fixtures are disposable. Use the
provided empty v2 project in the default native editor. Do not save this replay.

At 1280×720 and 1× choose Manual view 0.5,−0.5,12. Resize the left divider
from x≈208 to x285 for Floor, or x273 for Fill. For Fill prepare four adjacent
floors, north/east/south/west in that order at −11.7, around the empty (0,0).
Reset the active field to zero. Type −11.7 but do not press Enter. Aim at the
actual shown (0,0); see replay.json for measured coordinates at each build.
The corrected toolbar starts on a stable wrap, so y394 replaces y384; on
the first press the map does not shift. With Floor, new #1 is at (0,0) −11.7.
With Fill, center #5 is at (0,0) −11.7 and north #1 (and IDs #2–#4) are kept.
Enter-first, Undo and Redo are controls, not required to get the correct result.

The other controls use Manual 0.5,0.5,40 at 1220×720 logical at 1× and
1.5×. The native output at 1.5× is 1830×1080 physical; compositor pointer
events address whole physical pixels rather than fractional toolkit points.
Native observed placement and split delivery are reported here; deterministic
same-update and reverse-direction details belong to the independent receipt.
Download this whole report folder for its linked images.
