# Preview free-look mode evidence

[Open the matched comparison](report.html) · [Phone comparison](interaction/phone.png) · [View menu](interaction/view-menu.png) · [Native trail and exact comparison checks](verification.json)

Private Sway 1.12, matching 1280×720 at 1× and stock dark theme; same pinned flat four-walled court with the east opening, a single amber Door on the south wall, and Start #1 North. Preview uses stationary Play only, never an actual turn or step. Intel Iris Xe / Mesa 26.3.1 / Vulkan match on both clean stock-feature releases. The before binary was built at d6cb495b, whose product and build inputs match base e0e24360 (only Markdown differs). The after binary is exact fb1f9aa2.

At the same virtual-pointer drag, Limited stops before the amber Door and Full shows it behind the player. The new View menu offers all three settings. Candidate Off uses an ordinary arrow cursor and the camera stays forward during the actual drag. The two held Off raw crops are not pixel-identical to the forward raw frame because the pointer is visible. The recorded small cursor bounds are the only excluded pixels; every camera pixel outside them matches exactly. No raw capture was edited. All releases show the exact original forward frame.

Phone images use identical Preview crop bounds with the North status visible, enlarged without altering their contents. Matching raw PNGs and the separate candidate interactions are included. Native frame validation is scoped to the private 1× compositor, not real hardware or Hyprland, and does not cover actual movement, Save, other scales, or restarting with stored preferences.
