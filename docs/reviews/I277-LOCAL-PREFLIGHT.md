# #277 local preflight review

[Issue #277](https://github.com/TrainerX493/BDRPG/issues/277) makes
formatting and targeted syntax/type checks available earlier in the
existing workflow. No GitHub workflow, tool pin, or required check changes.

| Round | Candidate tree | Independent result |
|---|---|---|
| R1 | `05a4d9a449e38e5af310471882b7b200c718b7ea` | Two workspace format checks, kernel host/Wasm checks, and intended Rust format and Bend frontend controls observed. Rust type control incomplete because it reused a cached clean build. |
| R1b | `5691e2687db47c353bc11540778729e98a43dde5` | [PASS: independent type-control correction and static reinspection](https://github.com/TrainerX493/BDRPG/issues/277#issuecomment-7905148664). |

The seven command rows and both shell blocks are unchanged from the
tested R1 guidance. R1b clarifies how to reuse the already provisioned
toolchain and registry cache without sharing target directories. With
separate fresh target directories, the independent reviewer confirmed
that each Rust specimen invoked the compiler: the clean specimen
passed, and the formatted bad specimen failed with E0308
(`expected u8, found bool`).

Desktop formatting was checked; no Desktop target was compiled for this
docs change. The Bend example checks are frontend-only, not proof replays.
These runs do not replace the ordinary Verify suite.
