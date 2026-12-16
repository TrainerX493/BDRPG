# #135 draft evidence manifest

- Product commit: `9c503013832a27bbc45422882f9ce52043a3a034`. Tests/docs qualification and draft head: `8fdebb77205fff574272bb791e1ef8778c7906d0`; tree `578e62190c0b2982db950b0e4824441e088040c8`. Implementation base: `203088bb9cc3a0b2b6fde96f3bbbbfc16d533155`.
- Independent exact-checkout gates: 256 workspace tests; 285 desktop tests in each of debug and release; formatting, Clippy, stock release build and normal desktop probes passed. The stock release binary embeds the exact clean commit.
- Independent supplemental in-memory check exercised production Preview input handling on the same head with a review-only test: Shift+Up through the missing edge, one cue despite held repeat, a fresh Forward cue, the existing confirmed wall cue, and unchanged paused/refusal/marker behavior. The temporary test was not part of the product tree.
- Native status: disposable baseline opened unpaused Preview at #30 North, with Pause visible on the retained frame. The automated check stopped because it could not recognize that control. No movement was sent, the candidate was not launched, and no matched native pixels or phone proof are available. Draft only; do not mark ready without that evidence. Hosted checks are not claimed here.

Astra 6.3 / Dots Codex
