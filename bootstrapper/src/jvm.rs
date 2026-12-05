// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use jni::{
    Env, JValue, jni_sig, jni_str,
    objects::{JClass, JObjectArray, JString},
    vm::{InitArgsBuilder, JavaVM},
};

use crate::consts::RUNTIME_DIR;

/// Locates the `libjvm` shared library: the system JVM (located via `JAVA_HOME`) when
/// `use_local_jvm` is set, otherwise the JVM bundled in the `runtime/` dir.
pub fn find_libjvm(app_dir: &Path, use_local_jvm: bool) -> Result<PathBuf> {
    let path = if use_local_jvm {
        let dir = java_locator::locate_jvm_dyn_library()
            .map_err(|err| anyhow!("Cannot locate the system JVM: {}", err))?;
        Path::new(&dir).join(java_locator::get_jvm_dyn_lib_file_name())
    } else {
        bundled_libjvm(app_dir)
    };
    if !path.exists() {
        return Err(anyhow!("JVM library not found: {}", path.display()));
    }
    Ok(path)
}

/// The path of the JVM bundled in the `runtime/` dir, whose layout differs per platform.
fn bundled_libjvm(app_dir: &Path) -> PathBuf {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "windows")] {
            app_dir.join(RUNTIME_DIR).join("bin").join("server").join("jvm.dll")
        } else if #[cfg(target_os = "linux")] {
            app_dir.join(RUNTIME_DIR).join("bin").join("server").join("libjvm.so")
        } else if #[cfg(target_os = "macos")] {
            app_dir
                .join(RUNTIME_DIR)
                .join("Contents")
                .join("Home")
                .join("lib")
                .join("server")
                .join("libjvm.dylib")
        }
    }
}

/// The home dir of the JVM bundled in the `runtime/` dir, whose layout differs per platform.
pub fn bundled_java_home(app_dir: &Path) -> PathBuf {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "windows")] {
            app_dir.join(RUNTIME_DIR)
        } else if #[cfg(target_os = "linux")] {
            app_dir.join(RUNTIME_DIR)
        } else if #[cfg(target_os = "macos")] {
            app_dir.join(RUNTIME_DIR).join("Contents").join("Home")
        }
    }
}

/// Creates the JVM in-process with the given classpath and options.
pub fn create_jvm(classpath: &str, jvm_args: &[String], libjvm: &Path) -> Result<JavaVM> {
    let mut arg_builder = InitArgsBuilder::new();
    arg_builder
        .try_option(format!("-Djava.class.path={}", classpath))
        .with_context(|| "Failed to parse jar args")?;
    for arg in jvm_args {
        arg_builder
            .try_option(arg.as_str())
            .with_context(|| format!("Failed to parse JVM arg: {}", arg))?;
    }
    let jvm_args = arg_builder
        .build()
        .with_context(|| "Failed to build JVM args")?;
    JavaVM::with_libjvm(jvm_args, || Ok(libjvm)).with_context(|| "Failed to launch JVM")
}

/// Builds the Java `String[]` of the ArkPets arguments.
pub fn build_args_array<'a>(
    args: &[String],
    env: &mut Env<'a>,
) -> Result<JObjectArray<'a, JString<'a>>> {
    // The array is typed as `String[]`, so its elements must be `JString`s.
    let j_args = JObjectArray::<JString>::new(env, args.len(), &JString::null())?;
    for (i, arg) in args.iter().enumerate() {
        let j_str = env.new_string(arg)?;
        j_args.set_element(env, i, &j_str)?;
    }
    Ok(j_args)
}

/// Sets the context ClassLoader of the current thread, which JavaFX FXML loading requires.
pub fn set_thread_class_loader(env: &mut Env, main_class: &JClass) -> Result<()> {
    let thread_class = env.find_class(jni_str!("java/lang/Thread"))?;
    let current_jvm_thread = env
        .call_static_method(
            thread_class,
            jni_str!("currentThread"),
            jni_sig!("()Ljava/lang/Thread;"),
            &[],
        )?
        .l()?;
    let current_class_loader = env
        .call_method(
            main_class,
            jni_str!("getClassLoader"),
            jni_sig!("()Ljava/lang/ClassLoader;"),
            &[],
        )?
        .l()?;
    env.call_method(
        current_jvm_thread,
        jni_str!("setContextClassLoader"),
        jni_sig!("(Ljava/lang/ClassLoader;)V"),
        &[JValue::Object(&current_class_loader)],
    )?
    .v()?;
    Ok(())
}
