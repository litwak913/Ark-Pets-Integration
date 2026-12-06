// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use std::env::{args, current_dir, set_current_dir};
use std::fs::{create_dir_all, read_to_string};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use jni::{JValue, jni_sig, jni_str, objects::JObject, strings::JNIString};
use log::{debug, info, warn};

use crate::config::Config;
use crate::consts::{LAUNCH_CONFIG_FILE, LAUNCHER_VERSION, LIBS_DIR, PLUGINS_DIR};
use crate::jvm::{
    build_args_array, bundled_java_home, create_jvm, find_libjvm, set_thread_class_loader,
};
use crate::logger::level_filter_from_usize;
use crate::paths::{get_jar_list, join_classpath};
use crate::platform;

/// The launcher's main flow: init, load the config, prepare the environment,
/// create the JVM and finally call the ArkPets main class.
pub fn launcher_main() -> Result<()> {
    // 1. Init Launcher
    info!("ArkPets Bootstrapper V{}", LAUNCHER_VERSION);
    let app_dir = init_launcher()?;

    // 2. Load Config
    let config = load_config(&app_dir)?;
    log::set_max_level(level_filter_from_usize(config.launcher.log_level));

    // 3. Prepare environment
    // 3.1. Platform
    platform::prepare(config.launcher.console)?;
    apply_user_data_dir(&config)?;
    // 3.2. Dirs and Jars
    info!("Searching main and plugin jars");
    let classpath = build_classpath(&app_dir, &config)?;
    debug!("Jar list: {}", classpath);

    // 4. Init the JVM
    info!("Initializing the JVM");
    let libjvm_path = find_libjvm(&app_dir, config.runtime.use_local_jvm)?;
    debug!("JVM Library path {}", libjvm_path.display());
    let mut jvm_args = config.runtime.jvm_args.clone();
    if !config.runtime.use_local_jvm {
        // The bundled JVM must expose its home, since ArkPets spawns pet processes with java.home/bin/java.
        let java_home = bundled_java_home(&app_dir);
        debug!("JVM Home path {}", java_home.display());
        jvm_args.push(format!("-Djava.home={}", java_home.display()));
    }
    let jvm = create_jvm(&classpath, &jvm_args, &libjvm_path)?;

    // 5. Find main class and prepare JVM environment
    info!("Preparing the JVM environment");
    let main_class_name = JNIString::new(config.arkpets.main.replace('.', "/"));
    // The process arguments are appended to the configured ones, so that launchers such as
    // launchd can pass flags like --direct-start to the ArkPets main class.
    let mut ap_args_vec = config.arkpets.args.clone();
    ap_args_vec.extend(args().skip(1));
    // Since jni 0.22 the JNI environment is only lent to us inside a closure, so the whole
    // JVM-side work happens here. The thread stays attached until it exits.
    jvm.attach_current_thread(|env| -> Result<()> {
        let ap_main_class = env
            .find_class(&main_class_name)
            .with_context(|| format!("Cannot find main class {}", config.arkpets.main))?;
        let ap_args = build_args_array(&ap_args_vec, env)?;
        set_thread_class_loader(env, &ap_main_class)?;

        // 6. It's Goldenglow time!
        info!("It's Goldenglow time!");
        env.call_static_method(
            ap_main_class,
            jni_str!("main"),
            jni_sig!("([Ljava/lang/String;)V"),
            &[JValue::Object(&JObject::from(ap_args))],
        )?
        .v()?;
        Ok(())
    })
    .with_context(|| "Cannot attach the current thread")?;
    Ok(())
}

/// Logs the working dir and determines the app dir.
fn init_launcher() -> Result<PathBuf> {
    let current_work = current_dir().with_context(|| "Cannot determine working path")?;
    info!("Current working dir is {}", current_work.display());
    let app_dir = resolve_app_dir()?;
    info!("Launcher dir is {}", app_dir.display());
    Ok(app_dir)
}

/// Resolves the app dir: debug builds use a locally installed ArkPets, release builds use the dir
/// containing the executable.
fn resolve_app_dir() -> Result<PathBuf> {
    cfg_if::cfg_if! {
        if #[cfg(debug_assertions)] {
            debug_app_dir()
        } else {
            use std::env::current_exe;

            let mut app_dir = current_exe().with_context(|| "Cannot determine application path")?;
            app_dir.pop(); // the dir containing the executable
            if cfg!(target_os = "macos") {
                app_dir.pop(); // the .app bundle root
            }
            Ok(app_dir)
        }
    }
}

/// Resolves the app dir used by debug builds, which run against a locally installed ArkPets:
/// the `ARKPETS_APP_DIR` env, or else the default install location of the platform.
#[cfg(debug_assertions)]
pub fn debug_app_dir() -> Result<PathBuf> {
    use anyhow::anyhow;

    if let Ok(dir) = std::env::var(crate::consts::APP_DIR_ENV)
        && !dir.trim().is_empty()
    {
        return Ok(PathBuf::from(dir));
    }
    cfg_if::cfg_if! {
        if #[cfg(target_os = "macos")] {
            Ok(PathBuf::from("/Applications/ArkPets.app"))
        } else if #[cfg(target_os = "windows")] {
            dirs::data_local_dir()
                .map(|dir| dir.join("Programs").join("ArkPets"))
                .ok_or_else(|| anyhow!("Cannot determine the app dir"))
        } else {
            Err(anyhow!("Set {} to the app dir", crate::consts::APP_DIR_ENV))
        }
    }
}

/// Reads and parses `launch.toml` from the app dir.
fn load_config(app_dir: &Path) -> Result<Config> {
    let toml_path = app_dir.join(LAUNCH_CONFIG_FILE);
    info!("Loading config {}", toml_path.display());
    let toml_content = read_to_string(&toml_path)
        .with_context(|| format!("Cannot read config {}", toml_path.display()))?;
    toml::from_str(&toml_content).with_context(|| "Cannot parse config toml")
}

/// Switches the working dir to the user data dir, if the config asks for it.
fn apply_user_data_dir(config: &Config) -> Result<()> {
    if !config.runtime.use_user_data {
        return Ok(());
    }
    let mut user_data =
        dirs::data_local_dir().with_context(|| "Cannot determine user data path")?;
    user_data.push("ArkPets");
    if !user_data.exists() {
        create_dir_all(&user_data).with_context(|| "Cannot create user data path")?;
    }
    info!("Setting working dir to {}", user_data.display());
    set_current_dir(user_data).with_context(|| "Failed to set working dir")
}

/// Builds the classpath: the main jar followed by every plugin jar.
fn build_classpath(app_dir: &Path, config: &Config) -> Result<String> {
    debug!("Searching for the main jar");
    let main_jar_path = app_dir
        .join(LIBS_DIR)
        .join(format!("desktop-{}.jar", config.arkpets.ver));
    debug!("Main jar path {}", main_jar_path.display());

    debug!("Searching for the plugin jars");
    let plugins_lib_path = ensure_plugins_dir(app_dir)?;
    debug!("Plugins path {}", plugins_lib_path.display());

    let mut jar_paths = vec![main_jar_path];
    jar_paths.extend(get_jar_list(&plugins_lib_path)?);
    join_classpath(&jar_paths)
}

/// Returns the plugins dir, creating it if it doesn't exist yet.
fn ensure_plugins_dir(app_dir: &Path) -> Result<PathBuf> {
    let plugins_lib_path = app_dir.join(PLUGINS_DIR);
    if !plugins_lib_path.exists() {
        warn!("Plugins directory doesn't exist, creating it");
        create_dir_all(&plugins_lib_path).with_context(|| "Failed to create plugins directory")?;
    }
    Ok(plugins_lib_path)
}
