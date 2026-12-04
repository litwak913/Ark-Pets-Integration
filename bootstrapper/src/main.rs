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
use log::info;

#[cfg(debug_assertions)]
use crate::consts::APP_DIR;
use crate::dialog::show_err;
use crate::launcher::launcher_main;
#[cfg(target_os = "macos")]
use crate::platform::start_cocoa_thread;

fn main() {
    #[cfg(debug_assertions)]
    let _ = std::env::set_current_dir(APP_DIR);

    if let Err(err) = logger::init(log::LevelFilter::Debug) {
        show_err(format!("Failed to init logger: {}", err));
        exit(-1);
    }

    cfg_if::cfg_if! {
        if #[cfg(target_os = "macos")] {
            // The JVM must run on a worker thread while the main thread runs the Cocoa run loop.
            info!("Starting Worker Thread");
            std::thread::spawn(|| {
                if let Err(err) = launcher_main() {
                    fail(&err);
                }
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
    error!("{:#}", err);
    show_err(format!("{:#}", err));
}

/// Reports the error and terminates the process.
fn fail(err: &anyhow::Error) -> ! {
    report(err);
    exit(-1)
}
