# Start menu

Opened with ⌘K or the taskbar's menu button. The theme picks the layout.

| Layout | Used by | Content |
|---|---|---|
| `windows` | Windows | Search, pinned apps, all apps, user bar with power actions |
| `cinnamon` | Cinnamon | Favorites rail, categories, app list |
| `grid` | Apple | Full-screen grid over the wallpaper |

## Behavior

- The search field has focus on opening. Return launches the best match. Escape or clicking elsewhere closes the menu.
- Matching is fuzzy and ignores case.
- Apps come from `/Applications`, `/System/Applications` and `~/Applications`, one subfolder deep.
- Categories come from each app's `Info.plist`; apps that declare none are under Other or Utilities.
- Power actions: Personalize, Sleep, Quit luma.

| Feature | State |
|---|---|
| Three layouts, search, launch, pin from the right-click menu | Done |
| Arrow keys to move between results | Planned (M2) |
| Rank by how often and how recently used | Planned (M2) |
| Restart and Shut Down | Planned (M3) |
| Global hotkey to summon luma from any app | Planned (M3) |
| Files and settings panes in results | Planned (M4) |
