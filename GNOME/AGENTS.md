# AGENTS.md

Guidance for AI coding agents working on the **ArkPets GNOME integration extension**.

## Project Overview

A GNOME Shell extension that exports window query/control D-Bus methods for ArkPets,
modified from [window-calls](https://github.com/ickyicky/window-calls).
On Wayland an application cannot move its own windows, so ArkPets calls this extension instead.

- **UUID**: `arkpets-integration@harryh.cn` (see `metadata.json`)
- **Supported shell versions**: 45–50 (`metadata.json` `shell-version`); when adding a new version,
  update both `shell-version` and the version-gated shims in `extension.ts`
- **Type hints**: `@girs/gnome-shell` is pinned to the **minimum** supported major (46) on purpose —
  calls to newer shell APIs need `as any` casts with an `eslint-disable` line and a comment,
  following the existing `unmaximize()` pattern

## Architecture

The entire extension is a single file, `extension.ts`. There are no prefs, no submodules, no state
beyond the exported D-Bus object.

- `MR_DBUS_IFACE` is the introspection XML — **this is the RPC contract with ArkPets**
  (`MutterInterface.java` in the ArkPets repo). See the root `AGENTS.md` for the cross-repo rules.
- The object is exported at `/org/gnome/Shell/Extensions/ArkPets` on the session bus in `enable()`
  and unexported in `disable()`. `disable()` must fully undo `enable()`.
- `session-modes` includes `unlock-dialog` so the extension keeps working on the lock screen —
  do not remove it.

### Method notes

- `List()`/`Details()` return window info tuples `(x, y, w, h, title, class, visible, id)`;
  windows on another workspace or minimized report `visible: false`.
- Windows are looked up by numeric MetaWindow id via `_get_window_by_wid`.
- `Version()` returns `"2.W"` on Wayland (or shell ≥ 50, where the X11 session is gone) and `"2.X"`
  on X11 — ArkPets branches on this string, so it is part of the contract.
- Missing windows log `console.debug('Not found')` and return a zeroed result instead of throwing.

## Building

Requires Node.js and pnpm.

```shell
pnpm install
pnpm build        # tsc + copy metadata.json into ./dist
pnpm package      # zip dist into arkpets-integration@harryh.cn.zip
pnpm install-ext  # install the zip via gnome-extensions (needs a logout/login)
pnpm lint         # eslint (uses the unstable_ts_config flag on purpose)
```

There are no tests; `pnpm lint` plus a successful `pnpm build` is the verification gate.

## Conventions

- **Style**: Prettier config in `.prettierrc` — 4-space indent, single quotes, no bracket spacing,
  `arrowParens: avoid`, print width 80. ESLint uses `strictTypeChecked` + `stylisticTypeChecked`
  (`eslint.config.ts`); GJS restrictions there are enforced as errors (e.g. `console.log()` over
  `log()`, template strings over `imports.format`, ES6 classes over `Lang.Class`).
- **Compatibility gates** (`this._shellVersion` parsed once in `enable()`) are the only allowed way
  to branch on shell version — do not re-parse `Config.PACKAGE_VERSION` elsewhere.
- Typings come from `ambient.d.ts` (`@girs/gjs` + `@girs/gnome-shell/ambient`); keep it as the
  single import site for ambient types.
- Comments and identifiers in English; `README.md` and `metadata.json` descriptions in
  Simplified Chinese (with English fallbacks kept as-is where they already exist).
- Every file keeps the `Copyright (c) 2024, Litwak913 / At GPL-3.0 License` header.
