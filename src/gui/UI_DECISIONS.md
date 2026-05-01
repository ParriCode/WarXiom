# Macroquad UI Placement Decisions

- The HUD uses a fixed top bar and bottom bar because the map needs the center of the screen for hex interaction.
- The top bar is split as resources, dice, and turn state/message. Resources get the widest section because they are scanned every turn.
- The bottom bar is split as bank, contextual action panel, and player summary. The bank stays left, player information stays right, and the center changes between construction, attack, and reinforce panels.
- The player summary panel gets a larger share of the bottom bar than the bank. It must show each player's territory counts and resource amounts clearly during normal play.
- Resource selectors use a grey frame by default and switch to blue when selected. This keeps the selected bank resource visible without adding extra text.
- Sliders use a larger horizontal hit area than the visible track so they can be dragged reliably with the mouse.
- The village menu is a floating panel at the upper-right of the map area. This keeps it near the map while avoiding overlap with the bottom construction controls.
- The village menu only handles building upgrades. Soldier recruitment is intentionally launched from the soldier construction card and then follows the map-hover recruitment flow.
- Recruitment preview remains next to the mouse as `actual:max`, because the max depends on the hovered hex and must update while moving.
- In soldier placement mode, the mouse wheel controls recruitment amount instead of map zoom. This avoids two actions fighting for the same input.
