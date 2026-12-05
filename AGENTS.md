# AGENTS.md

Guidance for AI coding agents working on the **Ark-Pets-Integration** repository.

## Project Overview

**Ark-Pets-Integration** ships companion components for [ArkPets](https://github.com/isHarryh/ArkPets),
an Arknights desktop pets application. It provides the native bootstrapper executable used to launch
ArkPets, and desktop-environment plugins that expose D-Bus methods for querying and controlling windows,
which ArkPets needs on Wayland (where clients cannot move their own windows).

- **Upstream repo**: a local checkout of ArkPets is expected at `~/Ark-Pets`; its own `AGENTS.md` describes the main application
- **License**: GPL-3.0; every source file starts with a short copyright header (`Copyright (c) 2024, Litwak913 / At GPL-3.0 License`) — keep it when creating files
- **Localization**: user-facing strings and READMEs are written in Simplified Chinese

## Repository Layout

Three fully independent components, each with its own toolchain, build system, and `AGENTS.md`.
There is no top-level build; always work inside the relevant subdirectory.

| Directory      | Component                                       | Language / build                     |
|----------------|-------------------------------------------------|--------------------------------------|
| `bootstrapper/` | Native launcher (`apbs2`) that boots a JVM in-process via JNI and starts ArkPets | Rust, Cargo |
| `GNOME/`       | GNOME Shell extension exposing window D-Bus methods (modified from [window-calls](https://github.com/ickyicky/window-calls)) | TypeScript, `tsc` + pnpm |
| `KWin/`        | KWin plugin exposing window D-Bus methods       | C++20, CMake + Qt6/KF6               |

## The D-Bus Contract with ArkPets

The plugins implement a fixed RPC contract consumed by ArkPets
(`core/src/cn/harryh/arkpets/rpc/` in the ArkPets repo: `MutterInterface.java` for GNOME, `KWinInterface.java` for KWin).
**Changing any method signature, window-info tuple, or version scheme here is a breaking change**
and must be coordinated with the corresponding interface in ArkPets, which also pins minimum versions
and installs/enables the plugins automatically via its `desktop/.../guitasks/envchecker`.

The two plugins intentionally differ in window identifiers and version reporting:

|                     | GNOME extension                                 | KWin plugin                                   |
|---------------------|-------------------------------------------------|-----------------------------------------------|
| D-Bus interface     | `org.gnome.Shell.Extensions.ArkPets`            | `org.kde.KWin.ArkPets`                        |
| Object path         | `/org/gnome/Shell/Extensions/ArkPets`          | `/ArkPets` (on the `org.kde.KWin` service)    |
| Window identifier   | numeric MetaWindow id (`u`)                     | KWin window `QUuid` string (`s`)             |
| Window info tuple   | `(iiuussbu)` — x y w h title class visible id   | `(iiuussbs)` — x y w h title class visible uuid |
| `Version()` returns | string `"2.W"` on Wayland / `"2.X"` on X11      | uint `2`                                      |
| Core methods        | `List` `Details` `MoveResize` `Activate` `Above` `Stick` `IsActive` `Mouse` | same, plus `TestStrutOutline` |

ArkPets uses the GNOME `Version()` string to decide whether window control is possible at all
(Wayland with the extension, X11 natively), so the `"2.W"`/`"2.X"` scheme is part of the contract.

## Conventions

- **Versioning**: component protocol/plugin versions are bumped in tandem with ArkPets releases
  (`GNOME/metadata.json` `version`, `KWin/CMakeLists.txt` `ARKPETS_INTEGRATION_VER`, which is also
  suffixed to the KWin plugin id `ArkPetsIntegration2`).
- **Commit messages**: conventional-commit type prefix (`feat:`, `fix:`, `chore:`, ...) followed by
  a short English or Chinese summary, matching the existing history.
- **Comments and docs**: code comments in English, READMEs in Simplified Chinese.
- Each component's own `AGENTS.md` documents its build commands and code style in detail — follow it there.
