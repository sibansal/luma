# Taskbar

| Style | Used by | Layout |
|---|---|---|
| `icons` | Windows | Menu button and app icons, centered or at the start; clock and tray at the end |
| `labels` | Cinnamon | Labeled Menu button, pinned launchers, a titled button per open item |
| `dock` | Apple | Menu bar on top and a floating dock |

Buttons shrink when there are many, so they do not cover the clock.

| Feature | State |
|---|---|
| Pinned apps, luma windows and running apps | Done |
| Running indicator; click to switch to an app | Done |
| Click a window button to focus or minimize it | Done |
| Show desktop (not in the dock style) | Done |
| Position: theme default, top, bottom | Done |
| Pin and unpin from the right-click menu | Done |
| Reorder pins by dragging | Planned (M2), edit `pinned` in `config.toml` for now |
| Individual windows of other apps | Planned (M3) |
| Left and right positions, auto-hide | Planned (M3) |
| Widgets: battery, network, volume | Planned (M3) |

The taskbar is inside luma's window. Keeping it visible over other apps is part of [shell mode](shell-mode.md).
