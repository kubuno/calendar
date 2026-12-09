//! Kubuno Calendar for Linux: the app of desktop/common with the local clock and the real calendar window
//! (`kubuno-calendar-desktop-ui`, run by the framework's portable host: its own title bar, the CPU renderer, the
//! X11 or Wayland backend). `--text` keeps the text user interface (the month grid and the agenda), which is also what
//! the app shows when no display server is reachable.
//!
//! `kubuno-calendar-desktop [--dark] [--culture fr|en] [--view month|week|day|year|schedule] [--date yyyy-mm-dd]
//!  [--days N] [--text] [--no-splash] [--sample | --doc <calendar-id>]`
//!
//! Not available here yet (they arrive with the platform services, PORTABLE-DESKTOP.md M5): the notification
//! balloons of the reminders (logged only), the system file dialogs of the iCalendar import/export.

#[cfg(unix)]
use kubuno_calendar_desktop_common::{app, platform::Platform};
#[cfg(unix)]
use kubuno_calendar_desktop_ui::WindowUi;

#[cfg(unix)]
fn main() {
    let platform = Platform::unix("linux");
    std::process::exit(app::run(platform, &app::WindowOrText(WindowUi)));
}

/// The workspace is also compiled on Windows (one cargo build of every project); this entry point is not for it.
#[cfg(not(unix))]
fn main() {
    eprintln!("kubuno-calendar-desktop is the linux entry point: on Windows run kubuno-calendar");
    std::process::exit(2);
}
