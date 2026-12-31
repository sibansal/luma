# Architecture

## Crates

```
crates/
  luma            UI (egui). State, views, taskbar, theming.
  luma-core       Pure logic: listing, file operations, app discovery,
                  search, themes, config. No UI, no macOS bindings.
  luma-platform   The only crate that calls macOS: open, Trash, icons,
                  wallpaper, running apps, sleep.
```

Dependencies point one way: `luma` uses both others, and they do not depend on each other. This keeps `luma-core` testable without a window and keeps `unsafe` code in one place.

## Data flow

egui redraws the interface from state each frame.

```
input ──> shortcuts / views ──> Vec<Action> ──> Luma::apply ──> state ──> next frame
```

Views do not change what they are drawing. They return `Action` values (`app.rs`), applied after the frame is drawn. A new feature usually means a new `Action`, its handling in `apply`, and a control that emits it.

## Modules in `luma`

| File | Role |
|---|---|
| `app.rs` | State, actions, shortcuts, icon and wallpaper caches |
| `shell.rs` | Composes a frame: wallpaper, taskbar, desktop, windows, menu, notices |
| `overlay.rs` | Shell mode: taskbar and menu windows above other apps |
| `wm.rs` | Window stacking, moving, resizing, title bars |
| `pane.rs` | One folder view's state, shared by windows and the desktop |
| `desktop.rs` | Desktop icons |
| `files.rs` | Files window contents and context menus |
| `menu.rs` | The three start menu layouts |
| `taskbar.rs` | The three taskbar styles |
| `personalize.rs` | Settings window |
| `paint.rs`, `style.rs` | Drawing helpers, theme to egui styling, system font |

Built-in wallpapers are generated in `luma-core/src/wallpaper.rs`.

## Threading

- Copy and move run on a worker thread and report back over a channel. One runs at a time.
- Listing, Trash, opening, app discovery, icon and wallpaper loading run on the UI thread. Running apps are polled every two seconds. Icons are limited to a few per frame. Listing and Trash move off the UI thread in milestone 2, since a slow network volume would stall the window.

## File safety

- Copy adds "copy" to a taken name. Move and rename refuse a taken name.
- A folder cannot be copied or moved into itself.
- A move across volumes deletes the original only after the copy succeeds.
- A failed copy removes only the partial output it created.
- The existence check and the write are separate steps, so another program creating the same name in between is not fully guarded against for files and renames.

## Stored data

In `~/Library/Application Support/luma/`:

| Path | Content |
|---|---|
| `config.toml` | Theme, wallpaper, taskbar position, hidden files, desktop icons, pinned apps |
| `themes/*.toml` | User themes |

A config file that cannot be read is reported and left untouched.

## macOS permissions

macOS asks before an app reads Desktop, Documents, Downloads and similar folders. A signed app bundle (milestone 2) is needed for those grants to persist reliably. Listing other apps' windows (milestone 3) needs Accessibility permission.
