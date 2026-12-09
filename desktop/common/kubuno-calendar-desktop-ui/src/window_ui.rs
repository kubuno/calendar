//! The windowed user interface of desktop/common's app ([`UiHost`]): the splash screen (Windows only), then
//! `Application::run(CalendarWindow)`.

use kubuno_calendar_desktop_common::app::Options;
use kubuno_calendar_desktop_common::platform::UiHost;

#[cfg(windows)]
use kubuno_desktop::View;

use crate::CalendarWindow;

/// The calendar window, on every operating system.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowUi;

impl UiHost for WindowUi {
    fn run(&self, options: &Options) -> i32 {
        match run_window(options.clone()) {
            Ok(()) => 0,
            Err(e) => {
                kubuno_desktop::tracing::error!("[calendar] {e:?}");
                1
            }
        }
    }
}

fn run_window(options: Options) -> kubuno_desktop::Result {
    kubuno_desktop::ui::diagnostics::set_display_name("Kubuno Calendar");
    if let Some(culture) = &options.culture {
        kubuno_desktop::resources::set_culture(culture);
    }
    if options.dark {
        kubuno_desktop::Application::set_theme(kubuno_desktop::ui::Theme::dark());
    }
    // The splash screen, first of all: it paints on its own thread while the dataset loads and the
    // window is built, and fades out once the window is on screen (`--no-splash` /
    // KUBUNO_NO_SPLASH=1 turn it off). Calendar has no artwork of its own yet: the Kubuno mark is used.
    // The framework's splash window exists on Windows only: elsewhere the app goes straight to its window.
    #[cfg(windows)]
    let splash = kubuno_desktop::SplashScreen::new()
        .artwork(kubuno_desktop::Artwork::Kubuno)
        .product("Kubuno Calendar")
        .version(env!("CARGO_PKG_VERSION"))
        .license(env!("CARGO_PKG_LICENSE"))
        .show();
    #[cfg(windows)]
    splash.step(crate::Resources::splash_loading_events(), 0.3);
    let window = CalendarWindow::new(options);
    #[cfg(windows)]
    {
        splash.step(crate::Resources::splash_building_window(), 0.7);
        splash.close_when(window.form());
    }
    kubuno_desktop::Application::run(window)
}
