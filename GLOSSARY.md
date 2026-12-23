# BendyDungeonMaker

BendyDungeonMaker is a reusable 3D dungeon and world authoring system for graph-constrained dungeon exploration and designated free-movement environments. Its domain separates authored construction, physical space, navigation, spatial behavior and camera presentation from the gameplay systems of consuming games. The [Master Development Directive](docs/MASTER-DEVELOPMENT-DIRECTIVE.md) is authoritative; this glossary names its concepts and does not override it.

## Language

### World organization

**Project**:
An independently authored collection of worlds, maps, assets, configuration and associated spatial definitions. A Project is distinct from the BendyDungeonMaker application repository.
_Avoid_: Game project when referring specifically to editor-authored content, repository.

**World**:
A collection of related **Maps** belonging to a **Project**, connected through physical alignment, logical connections or both.
_Avoid_: Level collection, overworld when referring to the entire world.

**Map**:
An independently editable and loadable spatial environment within a **World**, containing authored structures, surfaces, navigation, objects, regions and other spatial definitions.
_Avoid_: Level, floor, scene when referring to the authored map itself.

**Map Folder**:
An organizational grouping of **Maps** that does not imply spatial proximity, elevation or connectivity.
_Avoid_: Region, zone.

**Layer**:
An organizational grouping of authored elements within a **Map**, used for editing, visibility and selection management.
_Avoid_: Elevation, floor level, surface.

**Region**:
A spatially bounded portion of a **Map** associated with one or more environmental, traversal, camera or interaction settings.
_Avoid_: Layer, map folder.

**Map Instance**:
A particular runtime occurrence of a **Map**, with its own identity and **Runtime State**.
_Avoid_: Map copy, duplicated map, runtime instance (unqualified).

**Map Variant**:
An alternative form of a **Map** based on inherited authored data and explicit **Authored Overrides**. It is a **Presentation Variant**, a **State Variant** or a **Structural Variant**, and its overrides may target individual **Regions**, **Spatial Objects** and **Prefab Instances** within the map.
_Avoid_: Duplicate map, alternate instance.

**Physical Alignment**:
A spatial relationship between **Maps** expressed through compatible positions, elevations and orientations.

**Map Connection**:
An authored relationship between locations in different **Maps**, independent of whether those maps share physically aligned coordinates.
_Avoid_: Physical alignment, map adjacency.

### Spatial foundations

**Construction Grid**:
The cardinal horizontal reference grid used to organize and snap authored construction. It is an authoring aid rather than the definition of all possible movement.
_Avoid_: Navigation grid, movement graph.

**Cell**:
A discrete location within the **Construction Grid** at one **Elevation**. A Cell is an authoring coordinate, not necessarily a physical surface or navigation destination.
_Avoid_: Surface, node, floor, tile.

**Alignment Subgrid**:
A finer integer lattice within the **Construction Grid** on which structural endpoints and other exact authored positions can be represented.
_Avoid_: Secondary movement grid, floating-point grid.

**Subgrid Position**:
An exact horizontal position expressed as integer coordinates on the **Alignment Subgrid**.
_Avoid_: Cell coordinate when the position is not restricted to whole cells.

**Elevation**:
The vertical position of a spatial element relative to the applicable map reference.
_Avoid_: Layer, floor grouping.

**Elevation Increment**:
The configurable physical distance represented by 0.1 in the native editor, 0.25 m by default. The editor accepts tenths of this distance.

**Surface**:
An independently identified physical area that may provide support for traversal. Multiple Surfaces may share horizontal coordinates while differing in elevation or identity.
_Avoid_: Cell, layer, navigation node.

**Supporting Surface**:
The **Surface** associated with an entity's physical support or an **Anchor** at a particular location.

**Floor**:
An authored **Structural Component** that provides a walkable **Surface**. A Floor is placed using the **Construction Grid** but is not inherently limited to one **Cell**.
_Avoid_: Tile, Floor Group, storey.

**Anchor**:
An independently identified spatial location associated with a **Surface**, used as a reference for navigation, connections or other spatial relationships.
_Avoid_: Cell, connector, waypoint when referring to the underlying spatial identity.

**Floor Group**:
An organizational grouping of spatial content representing a recognizable architectural storey or floor.
_Avoid_: Surface, layer, elevation.

### Directional construction

**Directional Segment**:
A straight authored structural segment whose endpoints follow an allowed **Displacement Vector** and length multiple on the **Alignment Subgrid**. "Structural segment" remains acceptable as a generic description where this specific definition does not apply.
_Avoid_: Rotated grid, arbitrary-angle corridor.

**Displacement Vector**:
An integer horizontal offset defining the actual direction and base length of a **Directional Segment**.
_Avoid_: Compass angle, heading.

**Nominal Heading**:
A compass-direction label used to describe an orientation without necessarily specifying its exact geometric slope.
_Avoid_: Displacement vector, exact structural angle.

**Geometric Direction**:
The actual orientation of a structural segment determined by its endpoint displacement.

**Alignment Piece**:
An explicitly authored structural piece intended to resolve a positional offset between otherwise incompatible endpoints.
_Avoid_: Automatic corridor distortion, hidden adjustment.

**Loop Closure**:
A structural arrangement in which connected segment displacements return exactly to the starting position without residual offset.

**Guided Corner**:
A structural configuration with a predefined traversal route around a change in direction.
_Avoid_: Arbitrary curved construction, automatic branch selection.

### Structural construction

**Structural Component**:
A reusable building element such as a floor, wall, ceiling, doorway, pillar or railing.

**Structural Tile**:
A reusable, grid-oriented structural definition designed for placement using the **Construction Grid**, potentially containing multiple **Structural Components**. Use "tile" only in this or another qualified sense.
_Avoid_: Tile (unqualified), cell.

**Structural Module**:
A reusable architectural assembly with defined geometry and applicable surfaces, connectors, collision and navigation information.
_Avoid_: Mesh, decorative model, prefab when referring specifically to architectural construction.

**Prefab**:
A reusable assembly of authored elements that can be instantiated with its defined relationships and optional instance-specific overrides.
_Avoid_: Mesh, structural tile.

**Prefab Instance**:
One placement of a **Prefab** in a **Map**, with its own **Persistent Identity** and, by default, its own instance-local **Spatial State**.
_Avoid_: Prefab copy.

**Connector**:
A defined attachment interface on a **Structural Module**, describing where and how it can connect to compatible structure.
_Avoid_: Navigation link, event link, portal.

**Canonical Boundary**:
A single logical structural boundary associated with one or more adjacent surfaces, regardless of the side from which it is authored.
_Avoid_: Separate opposing walls.

**Boundary Face**:
The visual or interaction-facing side of a **Canonical Boundary**. Opposing faces may have different appearances while belonging to the same boundary.

**Unassigned Boundary**:
A structural edge without an explicit boundary assignment, whose resulting treatment may depend on automatic generation rules.
_Avoid_: Explicit opening.

**Generated Boundary**:
A **Canonical Boundary** derived from authored construction and applicable generation rules rather than an explicit boundary assignment.

**Boundary Override**:
An authored assignment that replaces or suppresses a generated boundary treatment.

**Explicit Opening**:
A **Boundary Override** intentionally specifying an unobstructed structural opening and suppressing an otherwise applicable generated wall.
_Avoid_: Missing boundary, deleted wall, unassigned boundary.

**Doorway**:
An architectural opening designed to permit passage through a **Canonical Boundary**.

**Door**:
A boundary-associated element that may change its physical obstruction and traversal permission according to its **Spatial State**.
_Avoid_: Doorway, portal.

**Structural Joint**:
A compatible connection or junction between structural elements, including straight, corner, end and branching arrangements.

### Geometry and navigation

**Geometry**:
The physical spatial form of authored or generated content, including its dimensions, position and shape.
_Avoid_: Navigation graph.

**Render Geometry**:
The visual representation of spatial content presented to the camera.
_Avoid_: Collision geometry.

**Collision Geometry**:
The spatial representation used to determine physical obstruction and contact, which may differ from **Render Geometry**.

**Navigation Graph**:
A directed graph of spatially embedded **Navigation Nodes** and **Navigation Links** representing candidate movement relationships.
_Avoid_: Construction grid, mesh, floor plan.

**Navigation Node**:
An identifiable location in the **Navigation Graph**, associated with an **Anchor** or an equivalent cardinal floor location.
_Avoid_: Cell, surface, connector.

**Navigation Link**:
A directed connection between two **Navigation Nodes**, describing a possible traversal relationship.
_Avoid_: Structural connector, event link.

**Generated Link**:
A **Navigation Link** derived from authored structure and applicable connection rules.

**Authored Link**:
An explicitly specified **Navigation Link** that does not depend solely on automatic neighbor connection rules.

**Stair**:
An **Authored Link** between different **Elevations** within one **Map** whose **Traversal Path** follows physical steps or a smoothed trajectory. Stairs that lead to another map are **Exits**.
_Avoid_: Steps (for the link), ramp, transition (unqualified), exit.

**Traversal**:
Following one **Navigation Link**. It succeeds only with **Topological Validity**, **Physical Traversal Validity** and **Runtime Permission**, which are evaluated independently.
_Avoid_: Move, walk (as the general term).

**Traversal Path**:
The spatial trajectory associated with physical movement along a **Navigation Link**.
_Avoid_: Navigation link when referring specifically to its physical trajectory.

**Traversal Profile**:
A definition of an entity's relevant movement characteristics, capabilities, restrictions and supported traversal types.
_Avoid_: Movement profile, Collision Profile.

**Collision Profile**:
The physical dimensions and collision shape used when determining whether an entity fits within spatial geometry.
_Avoid_: Movement profile, Traversal Profile.

**Clearance**:
The unobstructed physical space required by a **Collision Profile** at a location or throughout a **Traversal Path**.

**Topological Validity**:
The validity of a **Navigation Link** as a graph relationship, including its endpoints and direction.

**Physical Traversal Validity**:
The validity of a physical **Traversal Path** with respect to support, obstruction, clearance and the applicable traversal characteristics.

**Runtime Permission**:
The eligibility of a navigation relationship under the current **Spatial State**, capabilities and external conditions.
_Avoid_: Physical clearance, graph connectivity.

**Portal**:
A connection that transfers an entity between spatial locations without requiring a continuous physical traversal path between them.
_Avoid_: Door, ordinary navigation link, staircase.

**Exit**:
A **Portal** placed on a wall or floor that takes the player to another **Map** when they walk into it or interact with it, like Etrian Odyssey's stairs. By default its destination lines up with the destination map's position, but the author may place it anywhere. Its look, from a full staircase model to a texture on a wall, is presentation.
_Avoid_: Stair (for a link to another map), warp.

**Warp**:
A **Portal** the player triggers by stepping onto its floor location; a teleporter.
_Avoid_: Exit.

**Automatic Step**:
A generated step between compatible **Surfaces** whose authored elevation difference falls within the ordinary graph admission limit (native default 0.7 toolbar elevation). A link still needs a supported, unobstructed route; actual profiled discontinuities and legacy stair risers have a separate physical allowance.

**Inferred Ramp**:
A slope from an ordinary lower **Tile Space** toward a unique higher neighbor. It changes the support and clearance profile, not the number of destinations or the direction of a **Navigation Link**.

### Movement

**Discrete Movement**:
Movement between identifiable navigation locations along permitted **Navigation Links**.
_Avoid_: Grid movement when implying that every location must be a whole grid cell.

**Guided Movement**:
Movement constrained to a predefined **Traversal Path**, including specialized corners, stairs or other authored routes.

**Surface-Constrained Movement**:
Continuous movement within an explicitly designated traversable surface area, subject to collision and movement restrictions.
_Avoid_: Unrestricted free movement.

**Movement Mode**:
The movement model currently applicable to an entity, such as **Discrete Movement**, **Guided Movement** or **Surface-Constrained Movement**. It is distinct from the entity's **Traversal Profile** and **Collision Profile**.
_Avoid_: Movement profile, camera mode.

**Logical Heading**:
The directional orientation used to interpret movement and traversal input.
_Avoid_: Camera heading, geometric direction.

**Movement Intent**:
A requested movement action interpreted relative to the applicable movement mode and **Logical Heading**.

**Logical Step**:
A discrete traversal progression unit independent of physical travel distance and presentation duration.

**Forced Movement**:
Movement imposed by an active spatial behavior rather than requiring a new movement intent for each traversal step.

**Ice Traversal**:
A **Forced Movement** behavior that preserves the incoming movement direction until obstructed or until the entity enters, and stops on, the first location without ice.
_Avoid_: Directional force.

**Directional Force**:
A **Forced Movement** behavior that imposes an authored direction, such as wind, a current or a conveyor.

**Force Assignment**:
The association of a forced movement behavior with a location, supporting surface and applicable conditions.

**Traversal Interruption**:
A temporary suspension of ongoing traversal caused by an event requiring resolution before movement can continue.

**Suspended Traversal**:
The retained movement context of an interrupted traversal, including sufficient information to evaluate whether it may resume.

**Capability**:
An entity-associated permission or characteristic that may satisfy traversal or interaction conditions, independent of the consuming game's implementation of that characteristic.
_Avoid_: Item, skill, quest flag when referring to the editor's abstract permission.

### Spatial behavior and state

**Spatial Object**:
An independently authored object within a **Map**, potentially containing visual, physical, interaction or environmental behavior definitions.
_Avoid_: ECS entity when referring to persistent authored content.

**Spatial Behavior**:
An authored definition of how a spatial element responds to triggers, conditions or changes in state.
_Avoid_: Game mechanic when referring specifically to editor-owned spatial behavior.

**Spatial State**:
The current runtime values that describe the condition of spatial elements and environments, such as a door being open. Each value has a **State Scope**: an object, a **Prefab Instance**, a **Map**, a **Region** or a **World**.
_Avoid_: Game save, visual appearance, State Variant, environmental state.

**Trigger**:
A defined occurrence that initiates evaluation of an authored spatial behavior.

**Condition**:
A defined predicate that determines whether an interaction, action or traversal is applicable.

**Action**:
A defined operation requested when a spatial behavior executes.

**Response**:
The resulting spatial effect of an action or state change, such as a change in collision, navigation, visibility or presentation.

**Event Link**:
An authored relationship connecting an event or trigger to an action or behavior target.
_Avoid_: Navigation link, structural connector.

**State Scope**:
The ownership boundary within which a **Spatial State** value is defined, shared or isolated: an object, a **Prefab Instance**, a **Map**, a **Region** or a **World**.

**State Persistence**:
The policy governing whether a **Runtime State** value is retained, reset or externally restored.

**External Event**:
An event exchanged between the spatial runtime and a consuming game's systems without requiring the editor to implement those systems.
_Avoid_: Combat implementation, quest implementation.

### Assets and presentation

**Asset**:
A reusable resource associated with authored content, such as a model, material, texture, sound or animation.
_Avoid_: Structural module when referring only to its underlying resource.

**Asset Definition**:
The authored information describing an **Asset** and its applicable role, relationships or spatial properties.

**Asset Library**:
A reusable collection of assets and associated definitions available to one or more projects.

**Asset Workshop**:
The authoring environment for configuring imported assets and their applicable structural, collision, navigation and behavior information.

**Architectural Theme**:
A coordinated collection of visual definitions used to present architectural content without inherently changing its traversal behavior.
_Avoid_: Map variant, traversal profile.

**Presentation Variant**:
A **Map Variant** that changes visual, lighting or audio presentation without inherently altering spatial structure.

**State Variant**:
A **Map Variant** that provides an authored alternative environmental definition, which may change object behavior, visibility or available traversal without a separate structural map. It is authored data, not **Spatial State**.
_Avoid_: Spatial state variant, spatial state.

**Structural Variant**:
A **Map Variant** containing explicit structural additions, removals or overrides relative to its base map.

### Cameras

**Camera Rig**:
A reusable authored camera configuration defining viewing position, orientation, following behavior and other presentation parameters.
_Avoid_: Movement mode.

**Camera Heading**:
The horizontal orientation of the camera, independent of the entity's **Logical Heading**.

**Free Look**:
Camera rotation that does not inherently alter the entity's logical movement orientation.

**Camera Recenter**:
The restoration of the camera toward its currently applicable authored or movement-relative orientation.

**Terrain-Aligned Camera**:
A **Camera Rig** whose orientation may follow the inclination of the supporting terrain or traversal route.

**Camera Region**:
A **Region** that associates spatial locations with applicable camera settings or transitions.

**Camera Rail**:
An authored spatial path used to control camera presentation independently of the entity's traversal path.
_Avoid_: Navigation link, guided movement route.

**Camera Transition**:
A defined change between camera configurations, evaluated according to spatial progress, time, distance or an event.

**Camera Obstruction**:
An interference between the intended camera presentation and eligible spatial geometry.

### Authoring and exploration

**Structural Painting**:
The placement or modification of architectural elements using construction-aware editing tools.
_Avoid_: Decorative placement.

**Detail Placement**:
The positioning of decorative or functional elements within an authored environment independently of ordinary structural painting.

**Reference Overlay**:
A read-only representation of another map, layer or floor grouping used for comparison and spatial alignment during authoring.

**Cartography**:
The map representation of spatial locations, routes, boundaries and markers intended for navigation or exploration reference.
_Avoid_: Render geometry, navigation graph.

**Cartographic Discovery**:
The runtime knowledge of an environment represented by discovered or revealed cartographic information.
_Avoid_: Physical visibility, traversal permission.

**Exploration Preview**:
An editor-hosted spatial runtime session used to inspect and test an authored environment.
_Avoid_: Authored map, game save.

**Debug Scenario**:
A reusable set of temporary exploration conditions, such as starting location, state values and capabilities.

### Authored data and runtime

**Authored Data**:
Persistent spatial information explicitly defined or accepted by the designer.
_Avoid_: Compiled geometry, runtime state.

**Derived Data**:
Information generated from **Authored Data** according to applicable compilation rules.
_Avoid_: Authored override, authoritative source.

**Authored Override**:
An explicit designer-defined replacement or modification of inherited or generated information.

**Transaction**:
An ordered batch of authoring commands that either produces a new **Revision** in full or is rejected with no effect. Each painting stroke or other meaningful edit is one Transaction and one undo step.
_Avoid_: Change, operation, commit.

**Revision**:
One immutable state of a **Map**'s **Authored Data**, produced by a **Transaction** and compiled into a **Compiled Map**.
_Avoid_: Version, snapshot.

**Compiled Map**:
A derived spatial representation of a particular authored map revision containing applicable geometry, navigation and runtime definitions.
_Avoid_: Authored map, runtime instance.

**Spatial Runtime**:
The reusable execution system responsible for interpreting compiled spatial data, traversal, environmental behavior and camera definitions.
_Avoid_: RPG engine, editor.

**Runtime State**:
The values belonging to a **Map Instance** or **Exploration Preview** while it runs: its **Spatial State**, **Traversal State**, **Camera State** and **Cartographic Discovery**. Individual values may be retained or restored according to their **State Persistence**.
_Avoid_: Authored defaults, transient state (it is not necessarily transient).

**Traversal State**:
The part of **Runtime State** describing an entity's movement: its current location, **Logical Heading**, **Movement Mode** and any **Suspended Traversal**.
_Avoid_: Player state, position (alone).

**Camera State**:
The independently managed part of **Runtime State** describing presentation: the active **Camera Rig**, **Camera Heading**, free-look offset and transition progress. It never determines movement or navigation, with one exception: under movement-triggered recentering, a forward step may first turn the **Logical Heading** toward the view.
_Avoid_: Camera mode, view state.

**Persistent Identity**:
The stable identity of an authored element, unique within its kind and owner and independent of its editable name, position or presentation.
_Avoid_: Index, handle.

**Identity Retirement**:
The preservation of an element's previously allocated identity against reassignment to unrelated authored content after deletion or an abandoned editing branch.

**Unresolved Authoring**:
An authored configuration that can be retained for further editing but contains missing, incompatible or physically invalid spatial relationships.

**Spatial Diagnostic**:
An identified problem or advisory concerning authored or compiled spatial content, associated with the relevant spatial elements where possible.

**Browser Workshop**:
The legacy single-file browser prototype, preserved as a compatibility fixture with its own file formats, brushes and movement rules.
_Avoid_: Workshop (unqualified), Asset Workshop.

**Runtime Package**:
An exported collection of geometry and companion spatial data intended for consumption outside the graphical editor.
_Avoid_: Editable project, Blender source file.

## Relationships

- A **Project** contains one or more **Worlds** and references applicable **Asset Libraries**.
- A **World** contains **Maps** that may be grouped, aligned or logically connected.
- A **Map** contains authored structures, **Surfaces**, **Anchors**, **Regions** and **Spatial Objects**.
- A **Floor** provides a **Surface**; a **Cell** is only a location on the **Construction Grid**.
- A **Layer** organizes authored content; it does not determine physical elevation.
- A **Surface** may own multiple **Anchors**, and coincident positions do not imply identical ownership or connectivity.
- A **Structural Module** may define multiple components, surfaces and connectors.
- A **Canonical Boundary** may have multiple independently presented faces.
- A **Navigation Link** connects two navigation nodes and may have an associated traversal path.
- A structural **Connector**, **Navigation Link** and **Event Link** represent different relationships.
- A **Traversal** requires **Topological Validity**, **Physical Traversal Validity** and **Runtime Permission**, each evaluated independently.
- A **Movement Mode** and **Camera Rig** are independent. A **Movement Mode**, **Traversal Profile** and **Collision Profile** are also independent of each other.
- A **Spatial Behavior** relates triggers, conditions, actions, states and responses.
- A **Map Instance** uses compiled spatial definitions and maintains its **Runtime State**, which comprises **Spatial State**, **Traversal State**, **Camera State** and **Cartographic Discovery**.
- A **Map Variant** is a **Presentation Variant**, **State Variant** or **Structural Variant**. A **World** may eventually coordinate variant selection across its **Maps**.
- A **Transaction** produces a **Revision**; a **Compiled Map** is derived from one **Revision**.
- **Derived Data** originates from **Authored Data** and applicable authored overrides.
- An **Exploration Preview** uses the **Spatial Runtime** without inherently modifying authored content.

## Flagged ambiguities

- **Floor**: May mean a floor component, floor grouping or walkable surface. Prefer the specific term relevant to the discussion.
- **Tile**: May mean a construction cell or reusable structural tile. These are distinct concepts.
- **Level**: May mean a map, architectural storey or elevation index. Avoid unqualified use.
- **Node and Anchor**: A node participates in navigation topology; an anchor identifies a spatial location. The cardinal prototype combines some of these responsibilities.
- **Heading and Angle**: Nominal compass labels, actual geometric directions, logical movement headings and camera headings are separate concepts.
- **Opening and Absence**: An explicit opening suppresses generated boundaries; an unassigned boundary has no authored assignment.
- **Door and Doorway**: A door is a potentially stateful element; a doorway is an architectural opening.
- **Connection**: Qualify it as a structural connector, navigation link, event link or map connection.
- **Transition**: Qualify it as a **Camera Transition** or name the **Authored Link** kind (**Stair**, **Portal**, **Exit**, **Warp**).
- **Stair and Exit**: Resolved: what players call stairs between maps is an **Exit**; a **Stair** stays within one **Map**. In-map elevation changes use floors at different **Elevations**, joined by **Stairs**, ramps, bridges or raised platforms.
- **Free Movement and Free Look**: The former concerns spatial movement; the latter concerns camera rotation.
- **Workshop**: Resolved: write **Asset Workshop** or **Browser Workshop**, never the bare word.
- **State and Variant**: Resolved: **Spatial State** is runtime; **State Variant**, **Presentation Variant** and **Structural Variant** are authored.
- **Variant hierarchy**: Resolved: the three variant kinds are kinds of **Map Variant** whose overrides target elements within the map. Variant definitions scoped independently of a map (to a **Region**, **Prefab Instance** or **World**) are a possible P8 extension, not a current concept.
- **Spatial State and Runtime State**: Resolved: **Spatial State** is one part of **Runtime State**, alongside **Traversal State**, **Camera State** and **Cartographic Discovery**.
- **Map and Scene**: A Map is an authored spatial environment. An engine scene is an implementation-specific presentation of spatial content.
