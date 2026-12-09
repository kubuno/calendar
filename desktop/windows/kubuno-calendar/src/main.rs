//! Kubuno Calendar for Windows (`kubuno-calendar.exe`) - `Program.cs`: the app of desktop/common with the
//! Windows platform registered and the calendar window (`kubuno-calendar-desktop-ui`) as its user interface.
//!
//! `kubuno-calendar [--dark] [--culture fr|en] [--view month|week|day|year|schedule] [--date yyyy-mm-dd]
//!  [--no-splash] [--sample | --live]`

// A GUI application: no console window, in Debug too.
#![windows_subsystem = "windows"]

mod platform;

fn main() {
    let code = kubuno_calendar_desktop_common::app::run(platform::platform(), &kubuno_calendar_desktop_ui::WindowUi);
    std::process::exit(code);
}
