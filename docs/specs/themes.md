# Themes

A theme is one TOML file that sets the look and the layout: colors, start menu, taskbar, window buttons and wallpaper.

| Built in | Start menu | Taskbar | Window buttons |
|---|---|---|---|
| `cinnamon` (default) | Categories | Titled window list | Right |
| `windows` | Centered panel | Centered icons | Right |
| `apple` | Full-screen grid | Dock and menu bar | Left |

These are inspired by each desktop's layout. They include no vendor logos or artwork; wallpapers are drawn by luma.

## Custom themes

In Personalize (the gear icon), **Create theme from current** copies the active theme to a new file, switches to it and opens its folder. Edit the file, then press **Reload themes**.

Files live in `~/Library/Application Support/luma/themes/`. The file name is the theme's id. Reusing a built-in id replaces that theme.

```toml
name = "My Theme"
dark = true
menu = "windows"            # "windows", "cinnamon" or "grid"
window_controls = "right"   # "left" or "right"

[colors]                    # "#rrggbb"
background = "#1c1c1c"      # window contents
panel = "#242424"           # title bars, sidebars, menus
taskbar = "#101a24"
text = "#f2f2f2"
accent = "#0078d4"

[metrics]
corner_radius = 6
taskbar_height = 52.0

[taskbar]
style = "icons"             # "icons", "labels" or "dock"
position = "bottom"         # "top" or "bottom"
alignment = "center"        # "start" or "center", used by "icons"
menu_label = "Start"        # used by "labels"

[wallpaper]
pattern = "bloom"           # "bloom" or "waves"
from = "#0b1c3f"
to = "#04101f"
shapes = ["#1f6fe0", "#35b6ff", "#6a4cff"]
```

`menu`, `window_controls`, `taskbar.style` and `[wallpaper]` may be left out.

Planned: fonts, translucency blur (M3), an in-app theme editor (M4).
