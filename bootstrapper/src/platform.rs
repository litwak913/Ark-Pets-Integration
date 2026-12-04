// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use anyhow::Result;
use log::debug;

#[cfg(target_os = "macos")]
use objc2_core_foundation::{
    CFRunLoop, CFRunLoopRunResult, CFRunLoopTimer, kCFAllocatorDefault, kCFRunLoopDefaultMode,
};

/// Prepares the platform-specific environment before the JVM starts.
/// `console` requests a console on Windows and is ignored elsewhere.
#[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
pub fn prepare(console: bool) -> Result<()> {
    cfg_if::cfg_if! {
        if #[cfg(target_family = "unix")] {
            use anyhow::Context;

            debug!("Resetting signal handlers");
            reset_signal().with_context(|| "Cannot reset signal handlers")?;
        } else if #[cfg(target_os = "windows")] {
            if console {
                debug!("Allocating a console");
                open_console();
            }
        }
    }
    Ok(())
}

/// Resets the signal handlers to `SIG_DFL`, since the JVM installs its own.
#[cfg(target_family = "unix")]
pub fn reset_signal() -> Result<()> {
    use anyhow::bail;
    use libc::c_int;

    fn reset_signal_handler(signal: c_int) -> Result<()> {
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = libc::SIG_DFL;
            match libc::sigaction(signal, &action, std::ptr::null_mut()) {
                0 => Ok(()),
                _ => bail!("sigaction({}): {}", signal, std::io::Error::last_os_error()),
            }
        }
    }

    reset_signal_handler(libc::SIGBUS)?;
    reset_signal_handler(libc::SIGSEGV)?;
    reset_signal_handler(libc::SIGINT)?;
    Ok(())
}

/// Allocates a console for the process, so that the log output becomes visible.
#[cfg(target_os = "windows")]
pub fn open_console() {
    use windows_sys::Win32::System::Console::AllocConsole;

    // AllocConsole fails if the process already owns a console, which is harmless.
    if unsafe { AllocConsole() } == 0 {
        log::warn!(
            "Failed to allocate a console: {}",
            std::io::Error::last_os_error()
        );
    }
}

/// Runs the Cocoa run loop on the current thread, which AWT/Swing requires on macOS.
#[cfg(target_os = "macos")]
pub fn start_cocoa_thread() -> Result<()> {
    use std::ffi::c_void;
    use std::ptr;

    use anyhow::Context;

    extern "C-unwind" fn noop_timer(_timer: *mut CFRunLoopTimer, _void: *mut c_void) {}

    unsafe {
        let timer = CFRunLoopTimer::new(
            kCFAllocatorDefault,
            1e20,
            0.0,
            0,
            0,
            Some(noop_timer),
            ptr::null_mut(),
        )
        .with_context(|| "Failed to create timer")?;
        let current = CFRunLoop::current().with_context(|| "Failed to get mainloop")?;
        current.add_timer(Some(&*timer), kCFRunLoopDefaultMode);
        while CFRunLoop::run_in_mode(kCFRunLoopDefaultMode, 1e20, false)
            != CFRunLoopRunResult::Finished
        {}
    }

    Ok(())
}
