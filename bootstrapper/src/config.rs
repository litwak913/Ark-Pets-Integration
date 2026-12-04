// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use serde::Deserialize;

/// The `launch.toml` schema.
#[derive(Deserialize, Debug)]
pub struct Config {
    pub arkpets: ArkPetsConfig,
    pub runtime: RuntimeConfig,
    pub launcher: LauncherConfig,
}

#[derive(Deserialize, Debug)]
pub struct ArkPetsConfig {
    /// The arguments passed to the ArkPets main class.
    pub args: Vec<String>,
    /// The fully qualified name of the ArkPets main class.
    pub main: String,
    /// The ArkPets version, used to locate `app/desktop-<ver>.jar`.
    pub ver: String,
}

#[derive(Deserialize, Debug)]
pub struct RuntimeConfig {
    /// The extra options passed to the JVM.
    pub jvm_args: Vec<String>,
    /// Whether to use the user data dir as the working dir.
    pub use_user_data: bool,
    /// `true` loads the system JVM (located via `JAVA_HOME`),
    /// `false` loads the JVM bundled in the `runtime/` dir.
    pub use_local_jvm: bool,
}

#[derive(Deserialize, Debug)]
pub struct LauncherConfig {
    /// Whether to allocate a console. Windows only, ignored elsewhere.
    pub console: bool,
    /// The max log level: 0 = Off, 1 = Error, 2 = Warn, 3 = Info, 4 = Debug, 5 = Trace.
    pub log_level: usize,
}
