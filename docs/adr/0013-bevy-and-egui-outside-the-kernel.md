# Bevy and egui for the desktop editor, kept outside the kernel

The preferred rendering and desktop UI stack is Bevy with egui (Master §3); the isolated probe pins Bevy 0.20.0 and bevy_egui 0.43.1. The kernel crate depends on neither, so games, headless validation, export and tests never need the graphical editor. The stack lives in its own crate, currently `spikes/desktop`.

## Consequences

Upgrading or replacing the UI stack must not touch the authoritative model or the file format.
