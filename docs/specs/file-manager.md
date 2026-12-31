# File manager

Goal: cover everything people use Finder for. Files runs in [windows on the desktop](desktop.md).

## Behavior

- Folders are listed first, then files and apps, each sorted by name ignoring case.
- An `.app` bundle acts as one item: opening it launches it.
- Double click opens. Files open in their default app.
- No operation overwrites; see [file safety](../architecture.md#file-safety).

## Shortcuts

| Keys | Action |
|---|---|
| ⌘↓ or double click | Open |
| ⌘↑ | Enclosing folder |
| ⌘[ / ⌘] | Back / forward |
| Return | Rename |
| ⌘C / ⌘X / ⌘V | Copy / cut / paste |
| ⌘⌫ | Move to Trash |
| ⇧⌘N | New folder |
| ⇧⌘. | Show hidden files |
| ⌘R | Refresh |
| ⌘N / ⌘W | New Files window / close window |
| ⌘K | Start menu |

## Finder parity

| Feature | State |
|---|---|
| Browse, back, forward, up | Done |
| Sidebar with common places and volumes | Done |
| Several windows, clickable path | Done |
| List view with date and size | Done |
| Filter the current folder | Done |
| Open, rename, new folder, move to Trash | Done |
| Copy, cut, paste of one item | Done |
| Show package contents, hidden files | Done |
| Multiple selection | Planned (M2) |
| Arrow key navigation | Planned (M2) |
| Column headers and sorting | Planned (M2) |
| Refresh when files change on disk | Planned (M2) |
| Progress, cancel and undo for operations | Planned (M2) |
| Drag and drop | Planned (M2) |
| File clipboard shared with other apps | Planned (M2) |
| Icon, column and gallery views; tabs | Planned (M4) |
| Quick Look, Get Info, Open With | Planned (M4) |
| Search across the disk (Spotlight index) | Planned (M4) |
| Tags, compress, aliases, Trash view and Put Back | Planned (M4) |
| AirDrop and Share, iCloud status, network servers, eject | Planned (M4), feasibility to be checked |

## Known gaps

- Cut and copy are internal to luma. The system clipboard receives only the path as text.
- A new folder in a long list may need scrolling into view before it can be renamed.
- Folder copies keep file metadata, but not extended attributes of the folders themselves.
