# Wall Height Apply: matched native preservation

Two untouched frame pairs from a matched ordinary pointer interaction in the real Linux editor. At the ready frame, **Height Target (#7)** has **3.000 m / Revision 0** and the Wall height dialog has **3.751** entered. After one ordinary click on **Apply**, the dialog closes and both builds show **3.751 m** (right Inspector) and **Revision 1 / Unsaved** (bottom left). The fixture on disk did not change. All five captured frame pairs matched byte-for-byte; the two highest-signal pairs are included. The diff images are report visualizations; the before/after PNGs are unmodified.

| Release | Commit | Tree | Executable SHA-256 |
|---|---|---|---|
| Matched stock | `df1ed9624950d6eac4be19e2c570c1be21c37ca1` | `bb2440bcaad439d5b0a5cb4f78d59b645f37afcd` | `fe7e16f60c9bff7837ecf974d36759934dae209bc842bad06f35c0c8c2e8ae69` |
| Corrected #158 | `73366a893aabf10a10e73ec8b56e8732f13ede5a` | `ead73e03ba2439506a8ffa9dabda27cff4a2ea3f` | `949598261328c2095dab7d0d69493dc42a3bfcfd42905d10a5e1adc1895eb32d` |

Both are clean default-feature release builds. Same 1280×720 editor window at 1×, same theme and renderer, same private Sway/Wayland virtual pointer and retained virtual keyboard, same synthetic seed (SHA-256 `055d1b3ef8166d54e4dfc2cbc0c08f53a6922a7638472ebbdee79d4f19291948`). This used the existing height entry, not a proposed future elevation grid.

These screenshots show that ordinary pointer Apply still works; they do not show the nonpointer correction. The [independent Max review](https://github.com/TrainerX493/BDRPG/pull/158#issuecomment-7815129701) reports focused Space and addressed accessibility Apply passing with an unrelated press in the same editor input frame. With just the explicit-activation alternative removed, the same-frame assertion still passed and the expected keyboard outcome failed. No Save/reopen check, direct dispatcher or focus trace, physical hardware, or native accessibility-platform coverage is claimed. This is not a Bend proof.
