# A menu for the spaces in the space switcher

## Progress and current state

Status: `in progress`, approved with both recommendations. Next step: stage 1, then stage 2.

## Goal and non-goals

Today a right click on a space in the sidebar's switcher does nothing, and a space is edited or deleted only in the Library. It will show a native menu:

| Item               | What it does                                                                              |
| ------------------ | ----------------------------------------------------------------------------------------- |
| Change Space Icon… | The icon picker, in a popover on the space's button. A choice saves and closes it         |
| Rename Space…      | A name field, in a popover on the button, which keeps or leaves the name as a favourite's |
| Edit Space Theme…  | The theme picker, in a popover on the button                                              |
| (line)             |                                                                                           |
| Manage Spaces      | The Library, at Spaces                                                                    |
| (line)             |                                                                                           |
| Delete Space…      | The Library's question first, or its alert for the only space left                        |

It acts on the space clicked, without switching to it. The space being made and a window on a profile have no menu. The Library's own editing stays as it is.

## Read first

- `src/main/README.md`, `src/main/menus/README.md`, `src/main/ipc/README.md`, `src/renderer/README.md`
- `src/main/ipc/mod.rs` (`show_menu`, `menu_call`), `src/main/menus/download.rs`
- In `src/renderer/components/`: `sidebar/space-switcher.tsx`, `sidebar/item-actions.tsx`, `sidebar/favorite.tsx`, `space-fields.tsx`, `library/space-dialogs.tsx`, `library/library.tsx`, `sidebar/presentation.ts`

## Decisions

1. **Ellipses on the four items that open something to fill in or answer.** Recommended, as `.agents/skills/writing/SKILL.md` asks and Rename… and Delete Folder… do. Manage Spaces has none, as it only opens a view.
2. **The theme is saved once, as its popover closes.** Recommended. The picker reports every step of a drag, and each save writes the database, tells every window and counts an event. The picker is drawn with the theme it edits, so it previews it. The window takes the new theme on close.

## Where it lands

- **`src/main/menus/space.rs`, new.** Lists the menu and its IDs ("What each menu lists", `menus/README.md`). `menus/mod.rs` gives Rename and Delete their Windows icons.
- **`spaces.menu` in `src/main/ipc/spaces.rs` and `src/renderer/ipc/spaces.ts`.** Shows the menu and answers with the choice. It finds only the window, not through `menu_call`, which needs a Browser that an empty space may not have. Every choice opens something the page draws, so `spaces.rs` gains no action: saving and deleting go through its `update` and `delete`, which count them.
- **`src/strings/en/menus.json`.** A `space` group.
- **`components/sidebar/space-actions.tsx`, new.** What the menu's choice opens, for `space-switcher.tsx` to draw, as `item-actions.tsx` is for items. The menu holds the floating sidebar out with `useHoldUntil`.
- **`components/space-fields.tsx`.** `IconPopover` and `ThemePopover` can also be opened by their caller, anchored to the button, through `Popover`'s `anchored`.
- **`components/sidebar/rename-popover.tsx`, new.** The rename popover moved out of `favorite.tsx`, for both to use, so there is no second copy.
- **`components/space-dialogs.tsx`.** Moved from `library/`, as the sidebar now uses its delete dialogs too.
- **The Library's opening.** `LibraryReveal` names a section, with a download only for the downloads. `sidebar/presentation.ts` opens it for both, and `app.tsx` passes the sidebar a way to ask for Spaces.

No `State` field, and no new call between folders of `src/main/` in a direction not used today.

## Stages

1. `chore:` the moves: the dialogs, the rename popover, the popovers' caller-opened form, and `LibraryReveal`. Nothing looks different.
2. `feat:` the menu, its call, strings and actions.

## Verification

- On the Mac: `bun run check`, `bun run test:ts`, `bun run test:cargo`, `bun run format`. The same checks on the Windows laptop, which compiles its own menu code.
- A unit test that the menu lists its items in order.
- For the user to try: each item on the current space, on another space and on one drawn as a dot; with the sidebar floating; on a space with no tabs; Delete with one space left; renaming to nothing, which leaves the name; and dragging a space, which works as before.
