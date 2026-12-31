# luma documentation

| Document | What it covers |
|---|---|
| [Vision](vision.md) | What luma is, who it is for, principles, non-goals |
| [Architecture](architecture.md) | Crates, data flow, threading, safety rules |
| [Roadmap](roadmap.md) | Milestones and what comes next |
| [Development](development.md) | Build, run, test, conventions |

## Feature specs

| Spec | State |
|---|---|
| [File manager](specs/file-manager.md) | Basics work |
| [Desktop and windows](specs/desktop.md) | Basics work |
| [Start menu](specs/start-menu.md) | Basics work |
| [Taskbar](specs/taskbar.md) | Basics work |
| [Themes](specs/themes.md) | Works |
| [Shell mode](specs/shell-mode.md) | Basics work |

## Decisions

- [0001: UI toolkit](decisions/0001-ui-toolkit.md)

## Keeping docs current

- A change in behavior updates its spec in the same commit.
- Specs mark each item **Done** or **Planned**. Nothing is **Done** before it is in the code.
- A choice that is expensive to reverse gets a record in `decisions/`.
