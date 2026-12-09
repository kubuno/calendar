//! Kubuno Calendar for macOS: the app of desktop/common with the portable platform and its text user interface
//! (the month grid and the agenda). macOS overrides nothing yet; a native window and the macOS services join here
//! as implementations of the extension points of `kubuno_calendar_desktop_common::platform`.
//!
//! `kubuno-calendar-desktop [--culture fr|en] [--view month] [--date yyyy-mm-dd] [--days N] [--sample | --doc <calendar-id>]`

use kubuno_calendar_desktop_common::{app, platform::Platform};

fn main() {
    let platform = Platform { name: "macos", ..Platform::portable() };
    std::process::exit(app::run(platform, &app::TextUi));
}
