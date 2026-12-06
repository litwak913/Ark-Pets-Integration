// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

#![windows_subsystem = "windows"]

mod config;
mod consts;
mod dialog;
mod jvm;
mod launcher;
mod logger;
mod paths;
mod platform;

use std::process::exit;

use log::error;
#[cfg(target_os = "macos")]
use log::{info, warn};
#[cfg(target_os = "macos")]
use std::time::Duration;

use crate::dialog::show_err;
use crate::launcher::launcher_main;
#[cfg(target_os = "macos")]
use crate::platform::{start_cocoa_thread, stop_cocoa_thread, wait_cocoa_thread_exit};

/// The env that marks this process as an instance spawned by the ArkPets launcher.
const CHILD_ENV_NAME: &str = "ARKPETS_BOOTSTRAPPER_CHILD";

fn main() {
    #[cfg(debug_assertions)]
    if let Ok(app_dir) = launcher::debug_app_dir() {
        let _ = std::env::set_current_dir(app_dir);
    }

    if let Err(err) = logger::init(log::LevelFilter::Debug) {
        show_err(format!("Failed to init logger: {}", err));
        exit(-1);
    }

    cfg_if::cfg_if! {
        if #[cfg(target_os = "macos")] {
            // The JVM must run on a worker thread while the main thread runs the Cocoa run loop.
            info!("Starting Worker Thread");
            std::thread::spawn(|| match launcher_main() {
                Ok(()) => {
                    // The main class returned without terminating the JVM, so this process
                    // must not be left hanging on the Cocoa run loop.
                    info!("The main class returned, stopping the Cocoa thread");
                    let stopped = stop_cocoa_thread().is_ok()
                        && wait_cocoa_thread_exit(Duration::from_secs(2));
                    if !stopped {
                        warn!("The Cocoa thread did not stop in time, exiting directly");
                        exit(0);
                    }
                }
                Err(err) => fail(&err),
            });
            info!("Starting Cocoa Thread");
            if let Err(err) = start_cocoa_thread() {
                report(&err);
            }
        } else {
            if let Err(err) = launcher_main() {
                fail(&err);
            }
        }
    }

    exit(0)
}

/// Logs the error and shows it in a native error dialog.
fn report(err: &anyhow::Error) {
    if is_child_mode() {
        // The launcher reports the failure of its instances itself, so no dialog is shown here.
        eprintln!("[ERROR] Bootstrapper: {:#}", err);
    } else {
        error!("{:#}", err);
        show_err(format!("{:#}", err));
    }
}

/// Whether this process is an instance spawned by the ArkPets launcher.
fn is_child_mode() -> bool {
    std::env::var(CHILD_ENV_NAME).is_ok_and(|value| value == "1")
}

/// Reports the error and terminates the process.
fn fail(err: &anyhow::Error) -> ! {
    report(err);
    exit(-1)
}
