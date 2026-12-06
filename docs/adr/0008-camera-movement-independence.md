# Camera perspective does not determine movement mode

The camera determines presentation only (Master §3). The choice of **Camera Rig** never selects the **Movement Mode** (Master §6). **Camera Heading** and **Free Look** stay independent of the **Logical Heading**, and **Camera State** is managed separately within **Runtime State**. Obstruction fading and sphere casting change presentation, never collision or connectivity (S4). This allows a first-person dungeon to use third-person cameras, or an overhead view, without changing how the entity moves.

## Consequences

The one permitted coupling is explicit and opt-in. When movement-triggered recentering is active and the horizontal look range is at least 90°, forward movement may snap the Logical Heading toward the viewed direction. It can do so only among the headings that local navigation permits, and never into an unrelated or blocked passage (Master §10).
