//! Starting the app: what every OS entry point does, in one place.
//!
//! An entry point (`desktop/windows/kubuno-calendar`, later `desktop/linux/…`, `desktop/macos/…`) is a few
//! lines: it builds its [`Platform`](crate::platform::Platform) and its [`UiHost`](crate::platform::UiHost) and
//! calls [`run`].
//!
//! `kubuno-calendar [--dark] [--culture fr|en] [--view month|week|day|year|schedule] [--date yyyy-mm-dd]
//!  [--days N] [--text] [--no-splash] [--sample | --doc <calendar-id>]`
//!
//! Without `--doc` the app renders the offline sample dataset (`crate::sample`); with `--doc <calendar-id>` the
//! portable text UI reads that calendar from the account's server through the shell's token broker.

use kubuno_calendar_core::date::{Date, Lang};
use kubuno_calendar_core::model::{Calendar, EventInstance, Instant};

use crate::platform::{self, Platform, UiHost};
use crate::state::{CalendarView, ViewMode};

/// The program's name, as the shell's token broker and the logs know it.
pub const PROGRAM: &str = "kubuno-calendar";

/// How the app starts (its command line).
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// `--dark`: the dark theme.
    pub dark: bool,
    /// `--culture fr|en`: the UI language (else French).
    pub culture: Option<String>,
    /// `--view month|week|day|year|schedule|custom`: the view to open.
    pub view: Option<String>,
    /// `--date yyyy-mm-dd`: the date to anchor on (else today).
    pub date: Option<String>,
    /// `--doc <calendar-id>`: open this calendar live from the server (via the shell's token broker).
    pub doc: Option<String>,
    /// `--days N`: how many days the text agenda lists from the anchor date (else 14).
    pub days: Option<i64>,
    /// `--text`: the plain-text UI instead of the window (Linux and macOS entry points).
    pub text: bool,
    /// Render the offline sample dataset (the default when no `--doc` is given).
    pub sample: bool,
}

impl Options {
    /// The options of this process, read with the registered platform's rules.
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        Self { sample: platform::current().launch.sample_requested(&args), ..Self::parse(args.into_iter().skip(1)) }
    }

    /// Parses the arguments, program name excluded. Unknown `--options` are ignored.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut options = Options::default();
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            match a.as_str() {
                "--dark" => options.dark = true,
                "--culture" => options.culture = args.next(),
                "--view" => options.view = args.next(),
                "--date" => options.date = args.next(),
                "--doc" => options.doc = args.next(),
                "--days" => options.days = args.next().and_then(|d| d.parse().ok()),
                "--sample" => options.sample = true,
                "--text" => options.text = true,
                // Handled by the framework splash screen itself (reads the process arguments).
                "--no-splash" => {}
                _ => {}
            }
        }
        options
    }

    /// The UI language.
    pub fn lang(&self) -> Lang {
        Lang::from_tag(self.culture.as_deref().unwrap_or("fr"))
    }

    /// The view to open (`month` by default).
    pub fn view_mode(&self) -> ViewMode {
        self.view.as_deref().map(ViewMode::from_tag).unwrap_or(ViewMode::Month)
    }

    /// The initial calendar state (anchored on `--date` or today).
    pub fn initial_state(&self) -> CalendarView {
        let today = platform::current().clock.today();
        let mut v = CalendarView::new(today, self.view_mode(), self.lang());
        if let Some(d) = self.date.as_deref().and_then(Date::parse) {
            v.current = d;
        }
        v
    }

    /// The number of days of the text agenda (14 by default, 1 to 366).
    pub fn agenda_days(&self) -> i64 {
        self.days.unwrap_or(14).clamp(1, 366)
    }

    /// The dataset to show. Live loading is a later increment, so this is the sample for now, moved next to the date the app opens on (today unless `--date`).
    pub fn dataset(&self) -> (Vec<Calendar>, Vec<EventInstance>) {
        (crate::sample::calendars(), crate::sample::events_around(self.initial_state().current))
    }
}

/// Registers `platform`, reads the command line, and runs `ui` until it closes; returns the exit code.
pub fn run(platform: Platform, ui: &dyn UiHost) -> i32 {
    let name = platform.name;
    if !platform::install(platform) {
        tracing::warn!("[calendar] a platform was already registered; `{name}` is ignored");
    }
    let options = Options::from_args();
    // A calendar of the server (`--doc <id>`) borrows its access tokens from the Kubuno shell's token broker
    // (the installed shell's, or the sandbox's under `KUBUNO_SANDBOX_DIR`): Calendar never holds a password.
    if options.doc.is_some() {
        crate::live::install_broker();
    }
    ui.run(&options)
}

/// The user interface of the Linux and macOS entry points: the calendar window `W`, or the text UI with `--text`
/// and when no display server is reachable (a headless shell), so the app always shows something.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowOrText<W>(pub W);

impl<W: UiHost> UiHost for WindowOrText<W> {
    fn run(&self, options: &Options) -> i32 {
        if options.text {
            return TextUi.run(options);
        }
        if !display_available() {
            eprintln!("{PROGRAM}: no display server found (DISPLAY / WAYLAND_DISPLAY): showing the text UI (--text)");
            return TextUi.run(options);
        }
        self.0.run(options)
    }
}

/// Whether a window can be opened: always on macOS and Windows (the window server is the system); on the other
/// Unix systems an X11 or Wayland display must be named in the environment.
fn display_available() -> bool {
    if cfg!(any(target_os = "macos", windows)) {
        return true;
    }
    ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some_and(|s| !s.is_empty()))
}

/// The portable user interface: the current view as text. What the app shows on a system without a native
/// window yet, and what tests run.
#[derive(Debug, Default, Clone, Copy)]
pub struct TextUi;

impl TextUi {
    /// A plain-text month grid driven by the shared core - proof the core lays the view out without a window.
    pub fn render_month(state: &CalendarView, events: &[EventInstance], offset_minutes: i32) -> Vec<String> {
        use kubuno_calendar_core::layout::{layout_banners, month_grid, timed_events_for_day};
        let mut lines = vec![format!("Kubuno Calendar - {}", state.title())];
        let grid = month_grid(state.current, state.week_starts_on);
        for week in grid.chunks(7) {
            let banners = layout_banners(events, week, offset_minutes);
            let mut cells = Vec::new();
            for &day in week {
                let chips = timed_events_for_day(events, day, offset_minutes);
                let mark = if day == state.today { "*" } else { " " };
                cells.push(format!("{}{:>2}({})", mark, day.day, chips.len()));
            }
            lines.push(cells.join(" | "));
            if banners.rows > 0 {
                lines.push(format!("    banners: {} in {} row(s)", banners.segs.len(), banners.rows));
            }
        }
        lines
    }
}

impl TextUi {
    /// The agenda: the events that overlap the `days` days starting at `from`, in start order, one line each
    /// (`Wed 2026-10-14  13:00-14:00  Design review`). An all-day event shows `all day`.
    pub fn render_agenda(events: &[EventInstance], from: Date, days: i64, lang: Lang, offset_minutes: i32) -> Vec<String> {
        let until = from.add_days(days);
        let mut rows: Vec<(i64, String)> = Vec::new();
        for e in events {
            let (Some(start), Some(end)) = (Instant::parse(&e.starts_at), Instant::parse(&e.ends_at)) else {
                continue;
            };
            let (first, last, when) = if e.all_day {
                (start.utc_date(), end.utc_date(), "all day".to_string())
            } else {
                let (s, en) = (start.local(offset_minutes), end.local(offset_minutes));
                (s.date, en.date, format!("{:02}:{:02}-{:02}:{:02}", s.hour, s.minute, en.hour, en.minute))
            };
            if last.days_since(from) < 0 || first.days_since(until) >= 0 {
                continue;
            }
            let mut line = format!("{} {}  {:<11}  {}", weekday_name(first, lang), first.iso(), when, e.title);
            if last != first {
                line.push_str(&format!(" (until {})", last.iso()));
            }
            if let Some(place) = e.location.as_deref().filter(|l| !l.is_empty()) {
                line.push_str(&format!(" @ {place}"));
            }
            rows.push((start.epoch_seconds, line));
        }
        rows.sort();
        let mut lines = vec![format!("Agenda - {} to {}", from.iso(), until.add_days(-1).iso())];
        if rows.is_empty() {
            lines.push("  (no events)".to_string());
        }
        lines.extend(rows.into_iter().map(|(_, l)| format!("  {l}")));
        lines
    }
}

/// The three-letter weekday of a date in the UI language.
fn weekday_name(d: Date, lang: Lang) -> &'static str {
    const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const FR: [&str; 7] = ["lun", "mar", "mer", "jeu", "ven", "sam", "dim"];
    let table = if lang == Lang::Fr { &FR } else { &EN };
    table[d.weekday_mon0() as usize % 7]
}

impl UiHost for TextUi {
    fn run(&self, options: &Options) -> i32 {
        let state = options.initial_state();
        let offset = platform::current().clock.utc_offset_minutes();
        let days = options.agenda_days();
        let (month_events, agenda_events) = match options.doc.as_deref() {
            Some(id) => {
                let loaded = crate::live::fetch_month(id, state.current, state.week_starts_on)
                    .and_then(|m| crate::live::fetch_events(id, state.current, state.current.add_days(days)).map(|a| (m, a)));
                match loaded {
                    Ok(pair) => pair,
                    Err(e) => {
                        eprintln!("{PROGRAM}: cannot read calendar {id}: {e}");
                        return 1;
                    }
                }
            }
            None => {
                println!("(offline sample data - pass --doc <calendar-id> to read a calendar of the server)");
                let (_calendars, events) = options.dataset();
                (events.clone(), events)
            }
        };
        for line in TextUi::render_month(&state, &month_events, offset) {
            println!("{line}");
        }
        println!();
        for line in TextUi::render_agenda(&agenda_events, state.current, days, state.lang, offset) {
            println!("{line}");
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line() {
        let o = Options::parse(["--dark", "--culture", "en", "--view", "week", "--date", "2026-10-12"].map(String::from));
        assert!(o.dark);
        assert_eq!(o.lang(), Lang::En);
        assert_eq!(o.view_mode(), ViewMode::Week);
        assert_eq!(o.initial_state().current, Date::new(2026, 10, 12).expect("d"));
    }

    #[test]
    fn text_month_uses_the_core() {
        let state = CalendarView::new(Date::new(2026, 10, 12).expect("d"), ViewMode::Month, Lang::Fr);
        let lines = TextUi::render_month(&state, &crate::sample::events(), 0);
        assert!(lines[0].contains("Octobre 2026"));
        // The multi-day Conference banner spans a week boundary → a banner line appears in more than one week.
        assert!(lines.iter().filter(|l| l.contains("banners:")).count() >= 2);
        // Today (the 12th) is marked.
        assert!(lines.iter().any(|l| l.contains("*12(")));
    }

    #[test]
    fn agenda_lists_the_window_in_start_order() {
        let from = Date::new(2026, 10, 14).expect("d");
        let lines = TextUi::render_agenda(&crate::sample::events(), from, 3, Lang::En, 0);
        assert!(lines[0].contains("2026-10-14 to 2026-10-16"));
        let body = lines[1..].join("\n");
        // Wednesday's events come in start order; the Conference starts on the 15th.
        let order: Vec<usize> =
            ["Design review", "1:1 with Sam", "Dentist", "Pick up kids", "Conference"].iter().map(|t| body.find(t).expect(t)).collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{body}");
        assert!(body.contains("Wed 2026-10-14  13:00-14:00"));
        assert!(body.contains("(until 2026-10-19)"));
        // Outside the window.
        assert!(!body.contains("Sprint demo") && !body.contains("Birthday"));
    }

    #[test]
    fn agenda_applies_the_zone_offset_and_handles_empty_windows() {
        let from = Date::new(2026, 10, 12).expect("d");
        let lines = TextUi::render_agenda(&crate::sample::events(), from, 1, Lang::Fr, 120);
        assert!(lines[1].contains("lun 2026-10-12  09:00-09:15"), "{lines:?}");
        let empty = TextUi::render_agenda(&crate::sample::events(), Date::new(2027, 1, 4).expect("d"), 7, Lang::En, 0);
        assert_eq!(empty[1], "  (no events)");
    }

    #[test]
    fn days_option() {
        assert_eq!(Options::parse(["--days", "7"].map(String::from)).agenda_days(), 7);
        assert_eq!(Options::parse(["--days", "0"].map(String::from)).agenda_days(), 1);
        assert_eq!(Options::default().agenda_days(), 14);
    }
}
