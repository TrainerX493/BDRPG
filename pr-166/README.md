# Choose the Preview Start facing

[Matched before/after report](report.html) · [Native provenance and exact input trace](provenance.json) · [Synthetic fixture](fixture.json)

Both stock release builds used the exact same one-map fixture, 1280×720 native window at 1×, dark theme, and the same private Sway 1.12 display with Intel Iris Xe / Vulkan / Mesa 26.3.1-arch1.3.

| Matched state | What changed |
| --- | --- |
| [Start Inspector](before/start-inspector.png) → [candidate](after/start-inspector.png) | The old Start dot becomes a North arrow and the Inspector exposes four facing choices. North is selected on an existing map without facing metadata. |
| [First Play](before/play-north.png) → [candidate](after/play-north.png) | Both remain stationary on Tile Space #1, North, revision 0. The matched camera-image interior is pixel-identical. The candidate shows North in the Inspector. |

## Candidate only: choose East, then Play

The baseline has no Facing button. These are three frames of the candidate's actual interaction, not before/after pairs.

1. [East selected](candidate-only/east-inspector.png): East is selected, the 2D arrow points right, and the project shows revision 1, Unsaved.
2. [First Play facing East](candidate-only/east-preview.png): Tile Space #1, East, revision 1. The separate eastern floor appears ahead. No movement or look input occurred.
3. [Stopped](candidate-only/east-stopped.png): The editor returns to the East Inspector with the change still unsaved.

Only the isolated Wayland virtual pointer was used. Every original frame was inspected. No owner desktop, physical input, project, Save, reopen, native Undo/Redo, Play here, menu, or dialog was exercised. Both synthetic project copies remained byte-identical after process cleanup. This is not coverage of other scales, renderers, physical hardware, or the full regression suite.

[Phone comparison](phone.png) uses labeled 2× crops of the actual native frames. The matched full frames above remain the evidence record.
