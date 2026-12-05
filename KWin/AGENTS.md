# AGENTS.md

Guidance for AI coding agents working on the **ArkPets KWin integration plugin**.

## Project Overview

A KWin plugin (registered under the `KWin/Effect` service type) that exports window
query/control D-Bus methods for ArkPets. On Wayland an application cannot move its own
windows, so ArkPets calls this plugin instead.

- **Language**: C++20, Qt 6.4+ / KF 6 / KWin (Plasma 6), built with CMake ≥ 3.20 + extra-cmake-modules
- **Plugin id**: `ArkPetsIntegration2` — the `2` comes from `ARKPETS_INTEGRATION_VER` in
  `CMakeLists.txt` and is part of the id, so multiple protocol generations can coexist;
  bump it together with the ArkPets release it supports
- **Tested against**: KDE Plasma 6.1.4; keep the README's claim in sync when the tested
  version changes

## Architecture

| File                       | Responsibility                                                                 |
|----------------------------|--------------------------------------------------------------------------------|
| `main.cpp` / `plugin.cpp`   | Plugin factory and registration: registers the `org.kde.KWin` service and the `/ArkPets` object on the session bus, registers D-Bus meta types, creates the adaptor |
| `arkpetsintegration.h/.cpp`| The `ArkPets::ArkPetsIntegration` class implementing every D-Bus method; `AP_FIND_WINDOW` macro resolves a window by `QUuid` or returns the given "not found" value |
| `dbus.h`                   | Wire types `Details`, `DetailsList`, `MousePos` and their D-Bus operators — the tuple layout `(iiuussbs)` must stay identical to the XML |
| `info.cpp`                 | Window-info queries: `List`, `Details`, `IsActive`, `Mouse`, `Version`          |
| `action.cpp`               | Window mutations: `MoveResize`, `Above`, `Stick`, `Activate`, `TestStrutOutline` |
| `org.kde.KWin.ArkPets.xml` | D-Bus introspection XML — **the RPC contract with ArkPets** (`KWinInterface.java` in the ArkPets repo); the adaptor `arkpetsadaptor.h` is generated from it at build time |

Windows are identified by KWin's window `QUuid` string (not a numeric id — that's the GNOME variant;
see the root `AGENTS.md` for the cross-repo rules).

## Building

Requires GCC, CMake, extra-cmake-modules, and kwin with its headers.

```shell
cmake -DCMAKE_BUILD_TYPE=Release -B build
cmake --build build
sudo cmake --install build   # installs to /usr (kwin/plugins namespace)

# runtime enable/disable (custom targets call qdbus6 for you)
cmake --build build --target enable
cmake --build build --target disable
```

A logout/login is required after install for KWin to pick the plugin up.
There are no automated tests; a successful build plus manual `qdbus org.kde.KWin /ArkPets ...`
calls is the verification gate.

## Conventions

- **Formatting**: `.clang-format` is wired into CMake via `KDEClangFormat` and applied to all
  `*.cpp`/`*.h` files on configure — match it; don't hand-align code it will reflow
  (note the long `AP_FIND_WINDOW` macro lines are a consequence of this).
- **Logging**: use `qInfo()`/`qWarning()` with the `[ArkPets]` prefix; `QT_NO_DEBUG_OUTPUT`
  is defined in Release, so `qDebug()` is debug-only.
- **Naming/namespace**: everything lives in `namespace ArkPets`; keep new methods on
  `ArkPetsIntegration` and, if they take/return structured data, add the type to `dbus.h`
  plus `qDBusRegisterMetaType` in `plugin.cpp` and an annotation in the XML.
- Comments and identifiers in English; `README.md` and the `metadata.json`
  `Description[zh_CN]`/`Name[zh_CN]` entries in Simplified Chinese.
- Every file keeps the `Copyright (c) 2024, Litwak913 / At GPL-3.0 License` header.
