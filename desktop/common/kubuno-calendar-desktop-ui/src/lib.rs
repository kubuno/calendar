//! Kubuno Calendar's window - the portable user interface of the Calendar module's desktop app, written like a
//! Windows Forms application, over the portable app of `kubuno-calendar-desktop-common` (the launch options, the
//! view state, the sample data) and the shared engine (`kubuno-calendar-core`: the model, the month grid and the
//! layout math).
//!
//! It holds no operating-system code: the Windows, Linux and macOS entry points all run [`WindowUi`], and the
//! framework puts the window on screen (Win32 + Direct2D on Windows, the platform layer and the CPU renderer
//! elsewhere). The library holds everything the Visual Studio designer links to render the views:
//!
//! - `views/` - the main form [`CalendarWindow`] with its navigation toolbar, and the dialogs;
//! - `controls/` - the custom-drawn controls ([`MonthGrid`], [`TimeGrid`], [`AgendaList`]...) and the model they
//!   share with the window;
//! - `notify` - the reminder notifications (a notification-area balloon on Windows; logged only elsewhere until
//!   the platform notification service exists).

pub mod controls;
pub mod notify;
pub mod views;
mod window_ui;

pub use controls::agenda_list::AgendaList;
pub use controls::month_grid::MonthGrid;
pub use controls::time_grid::TimeGrid;
pub use views::calendar_window::CalendarWindow;
pub use window_ui::WindowUi;

// `Resources::app_title()`... - the strings of `resources/resources.kbres` (neutral English) and
// `resources/resources.fr.kbres`, in the current UI culture; `{Res key}` in the views.
kubuno_desktop::resources!(pub Resources, "resources/resources.kbres");
