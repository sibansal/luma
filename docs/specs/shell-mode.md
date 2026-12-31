# Shell mode

`cargo run --release` starts luma as a shell. `--windowed` runs it as one ordinary window instead.

## How it works

| Window | Layer | Content |
|---|---|---|
| Desktop | Just below normal app windows, size of the screen | Wallpaper, icons, Files windows, Personalize |
| Taskbar | Above apps and the Dock | Taskbar or dock |
| Start menu | Above apps, while open | Menu |

luma does not use macOS full screen, which is a separate Space that would be left behind when another app opened. The windows show on every ordinary Space. While luma is the active app, the Dock and menu bar auto-hide; macOS restores them when another app is active or luma quits. No system setting is changed unless you turn on Dock hiding.

Because the desktop is behind other apps, showing a Files window from the taskbar or menu first hides the other apps.

Code: `luma/src/overlay.rs` and `arrange_shell` in `luma-platform`.

## Hiding the Dock

Turn on **Keep the Dock hidden while luma runs** in Personalize. It is off by default and applies only in shell mode.

macOS cannot switch the Dock off, since the same process runs Mission Control. luma sets it to auto-hide with a 1000 second delay, saves the previous values to `~/Library/Application Support/luma/dock-backup`, and restarts the Dock. A small helper process restores them when luma ends for any reason.

If the Dock stays hidden (for example after a power cut), start luma and quit it again, or run:

```sh
cargo run --release -- --restore-dock
```

Without luma:

```sh
defaults delete com.apple.dock autohide-delay; defaults write com.apple.dock autohide -bool false; killall Dock
```

## Limits

- Maximized windows of other apps can extend under the taskbar. Reserving screen space needs the Accessibility API to resize them.
- An app in macOS full screen has its own Space, where the taskbar is not shown.
- Files windows cannot sit between other apps' windows; they live on the desktop.
- Right-click menus and tooltips are off in the shell's taskbar. Pin and unpin from the start menu.
- Only the main screen gets a desktop and taskbar.
- The menu bar, system dialogs and Finder stay part of macOS.

## Planned

| Feature | State |
|---|---|
| Desktop behind apps, taskbar and menu above them | Done |
| Keep other apps' windows clear of the taskbar | Planned (M3), needs Accessibility permission |
| Hide the Dock while luma runs, restored afterwards | Done |
| Start at login | Planned (M3) |
| Global hotkey for the start menu | Planned (M3) |
| Turn off Finder's desktop icons, restored on exit | Planned (M3) |
| Multiple screens | Planned (M3) |
