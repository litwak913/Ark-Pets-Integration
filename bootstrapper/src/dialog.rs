// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use native_dialog::{DialogBuilder, MessageLevel};

/// Shows a native error dialog. A failure to show the dialog is logged and otherwise ignored.
pub fn show_err(msg: impl ToString) {
    if let Err(err) = DialogBuilder::message()
        .set_level(MessageLevel::Error)
        .set_title("Start Failed")
        .set_text(msg)
        .alert()
        .show()
    {
        log::error!("Failed to show the error dialog: {}", err);
    }
}
