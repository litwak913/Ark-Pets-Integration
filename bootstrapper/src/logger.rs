// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use log::{LevelFilter, Metadata, Record, SetLoggerError};

/// Installs the stdout logger. The max level can be adjusted later with `log::set_max_level`.
pub fn init(filter: LevelFilter) -> Result<(), SetLoggerError> {
    log::set_boxed_logger(Box::new(Logger))?;
    log::set_max_level(filter);
    Ok(())
}

/// Maps the numeric `launcher.log_level` config value to a log level filter:
/// 0 = Off, 1 = Error, 2 = Warn, 3 = Info, 4 = Debug, 5 or above = Trace.
pub fn level_filter_from_usize(level: usize) -> LevelFilter {
    match level {
        0 => LevelFilter::Off,
        1 => LevelFilter::Error,
        2 => LevelFilter::Warn,
        3 => LevelFilter::Info,
        4 => LevelFilter::Debug,
        _ => LevelFilter::Trace,
    }
}

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        println!("[{}] Bootstrapper: {}", record.level(), record.args());
    }

    fn flush(&self) {}
}
