# Editor preview and consuming games share spatial execution

The **Exploration Preview** runs the same reusable Rust **Spatial Runtime** that consuming games use, wherever practical (Master §11, §13). Traversal, **Spatial Behavior**, **Forced Movement** and camera behavior that the designer tests in the editor are therefore the behavior the game ships. Debug changes (teleports, **Capability** overrides, **Debug Scenarios**) live in **Runtime State** and never modify the authored project. Saving a camera adjustment is an explicit, undoable **Transaction**.

## Consequences

The runtime has to stay usable without the editor GUI, and game-specific systems interact only through external conditions, events, typed properties and capability interfaces. The editor implements no general RPG gameplay.
