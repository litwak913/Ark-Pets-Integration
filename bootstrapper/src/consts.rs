// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

/// The dir containing the ArkPets jars.
pub const LIBS_DIR: &str = "app";
/// The dir containing the bundled JVM.
pub const RUNTIME_DIR: &str = "runtime";
/// The dir containing the plugin jars.
pub const PLUGINS_DIR: &str = "plugins";
/// The launcher config file, read from the app dir.
pub const LAUNCH_CONFIG_FILE: &str = "launch.toml";

/// The version of the launcher itself.
pub const LAUNCHER_VERSION: i32 = 1;

/// The app dir used by debug builds, which run against a locally installed ArkPets.app.
#[cfg(debug_assertions)]
pub const APP_DIR: &str = "/Applications/ArkPets.app";
