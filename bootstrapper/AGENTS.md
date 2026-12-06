# AGENTS.md

Guidance for AI coding agents working on the **ArkPets bootstrapper** (`apbs2`).

## Project Overview

A native Rust launcher for ArkPets. Instead of spawning `java`/`javaw`,
it creates a JVM **in-process** via the JNI invocation API and calls the configured ArkPets main class
(default `cn.harryh.arkpets.BootstrapLauncher`). This gives the pet window a single native process
(signal handling, macOS Cocoa run loop, icon/metadata on Windows) while keeping classpath and JVM
options configurable from a `launch.toml` file shipped next to the executable.

- **Language**: Rust 2024, binary crate named `apbs2` (ArkPets Bootstrapper 2), built with Cargo
- **Key crates**: `jni` (invocation API), `toml` + `serde` (config), `java-locator` (find system JVM),
  `native-dialog` (error popups), `log`, plus `windows-sys`/`objc2-core-foundation` platform crates
- **Platform-specific code** is confined to `platform.rs` and `#[cfg]`/`cfg_if` blocks — keep it that way

## Source Layout

| File          | Responsibility                                                                 |
|---------------|--------------------------------------------------------------------------------|
| `main.rs`      | Entry point only: init the logger, then run `launcher_main` (on a worker thread plus a Cocoa thread on macOS) |
| `launcher.rs`  | `launcher_main()` and its steps: init → load config → prepare env → create JVM → call main class |
| `config.rs`    | `launch.toml` schema (`Config` / `ArkPetsConfig` / `RuntimeConfig` / `LauncherConfig`) — deserialize only |
| `consts.rs`    | Layout of the distribution dir: `app/` (jars), `runtime/` (bundled JVM), `plugins/` (plugin jars), plus `launch.toml` and the launcher version |
| `jvm.rs`       | `find_libjvm`, `bundled_java_home`, `create_jvm`, building the Java `String[]` args, and `set_thread_class_loader` (required for JavaFX FXML to load resources) |
| `platform.rs` | `prepare()` plus Unix signal reset, Windows console, macOS Cocoa run-loop thread |
| `paths.rs`     | Jar discovery and classpath joining (platform path separator via `env::join_paths`) |
| `dialog.rs`    | `show_err` (native error dialog)                                              |
| `logger.rs`   | Minimal `log::Log` implementation printing to stdout, plus the `log_level` mapping |
| `build.rs`    | Windows-only: embeds `icon.ico` and cargo-env version info via `windows_exe_info` |

## Runtime Behavior Notes

- **Config discovery**: `launch.toml` is read from the app dir, which is the executable's parent on
  Windows (the install dir) and two levels up on macOS (i.e. the `.app` bundle root).
  `example.toml` documents the schema. Classpath is `app/desktop-<ver>.jar` + every jar in `plugins/`,
  joined with the platform separator.
- **Debug-vs-release paths differ**: debug builds do not use `current_exe()`. Their app dir is the
  `ARKPETS_APP_DIR` env, or else the default install location of the platform
  (`/Applications/ArkPets.app`, `%LOCALAPPDATA%\Programs\ArkPets`); the working dir is set to it on startup.
- **JVM lookup**: `use_local_jvm = true` loads the **system** JVM located via `java-locator`
  (`JAVA_HOME`), `use_local_jvm = false` loads the JVM bundled in the `runtime/` dir.
- **JVM home**: when the bundled JVM is used, `-Djava.home=<app dir>/runtime[/Contents/Home]` is appended to
  `runtime.jvm_args`, since ArkPets spawns its pet processes with `java.home/bin/java`.
- **Argument forwarding**: the process arguments (`std::env::args().skip(1)`) are appended to `arkpets.args`
  before the main class is called, so launchers such as launchd can pass flags like `--direct-start`.
- **Launcher config**: `launcher.console` decides whether a console is allocated on Windows (ignored
  elsewhere); `launcher.log_level` (0 = Off … 5 = Trace) is applied right after the config is loaded,
  so the messages logged before that use the initial Debug level.
- **macOS threading is load-bearing**: the JVM runs on a worker thread while the main thread runs a
  Cocoa `CFRunLoop` — required for AWT/Swing. Do not restructure `main()`.
- **The process never hangs after the main class returns**: on macOS the worker thread stops the
  main thread's Cocoa run loop (`stop_cocoa_thread` plus the bounded `wait_cocoa_thread_exit`,
  falling back to a direct `exit(0)`), so a main class that returns without calling
  `System.exit` cannot leave the process running forever.
- **Child mode**: when `ARKPETS_BOOTSTRAPPER_CHILD=1` is set (the ArkPets launcher sets it for the
  pet instances it spawns), failures are reported to stderr instead of a native error dialog,
  since the launcher shows its own error dialog.
- **Unix signals are reset to `SIG_DFL`** (SIGSEGV/SIGBUS/SIGINT) before the JVM starts; the JVM
  installs its own handlers.
- Failures surface through `anyhow` context chains and are shown via `show_err` + `exit(-1)`.

## Building

```shell
cargo build            # debug build
cargo build --release  # the shipped executable
cargo clippy           # lint before committing
cargo fmt              # default rustfmt profile; no rustfmt.toml overrides
```

There are currently no tests. The debug build runs against a locally installed ArkPets, whose dir
can be overridden with `ARKPETS_APP_DIR`.

## Releasing

Binaries are published by the `.github/workflows/bootstrapper.yml` workflow of this repo:
pushing a tag `bootstrapper-v<version>` (the suffix must equal the `version` in `Cargo.toml`)
builds `apbs2` for `x86_64`/`aarch64` Windows and macOS, and uploads the four release assets
(`apbs2-<version>-<triple>[.exe]`) to the GitHub Release of that tag.
The ArkPets build CI downloads them from that Release instead of compiling the bootstrapper itself.

## Conventions

- Comments and log messages in English; keep the existing `// step` numbering style in `launcher_main`.
- Prefer `anyhow` `Context` chains over `unwrap`/`expect` in `main`-path code.
- Platform differences go through `cfg_if::cfg_if!` blocks or function-level `#[cfg]` in
  `main.rs`/`platform.rs`; keep each branch small and documented.
