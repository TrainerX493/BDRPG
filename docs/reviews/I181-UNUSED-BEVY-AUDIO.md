# Exclude unused editor audio

[PR #181](https://github.com/TrainerX493/BDRPG/pull/181) · [Independent R1](https://github.com/TrainerX493/BDRPG/pull/181#issuecomment-7823334304).

The editor does not use audio. The desktop manifest keeps Bevy 0.20.1's 2D, 3D and UI feature groups and leaves out audio. The exact locked Linux dependency graphs confirm the default editor drops Bevy audio, Rodio, CPAL and ALSA. The optional remote feature still pulls in audio dependencies through Bevy's developer tools, but does not enable the audio plugin in the editor's default plugins. That optional build still needs its existing CI system packages.

R1 found no code or lockfile issues. It checked the four original hosted runs and independently verified the original two-file change carried through unchanged into current-base tree `8f2c1664717eec5bcb06f7efb04e9caa0e2e9f82` on `4d6eae46a5ab419cf2297cbb57be8eece701ac45`. The locked graph receipt manifest is `b09bb8b20abedfcbbd222f7cd7d4e72ac8da31538174182e302b7690144b889e`. The PR description now cites the review and labels the original CPU and log measurements as one-machine observations.

The reviewers did not reproduce the audio stall. This build configuration change does not verify the separate editor-behavior law tracked by [#160](https://github.com/TrainerX493/BDRPG/issues/160).
