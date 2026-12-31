# Shell mode

State: **planned** (M3). Today luma is an ordinary full-screen app.

## Intent

With shell mode on, luma is what you see at login and whenever no app is in front: files, launcher and taskbar, with the Dock and Finder out of the way.

## Approach

| Need | Likely mechanism |
|---|---|
| Start at login | `SMAppService` login item |
| Act as the desktop | Borderless window at desktop level on every Space, replacing the current native full screen |
| Taskbar above other apps | A separate always-on-top panel |
| Hide the Dock | Dock auto-hide setting, restored on exit |
| Reduce Finder | Turn off Finder's desktop icons; keep its process for system services |
| Running apps and windows | `NSWorkspace`; Accessibility API for individual windows |
| Summon from anywhere | Registered global hotkey |

## Limits

macOS has no supported way to replace its shell. The window server, menu bar, system dialogs and parts of Finder stay. Each mechanism above needs a prototype on the current macOS release before it is committed to.

## Requirements

- Opt-in, with one action to turn it off.
- Every system setting luma changes is restored on exit and can be restored by hand after a crash. The commands are documented here when the feature lands.
- If luma crashes, the Mac stays usable.
