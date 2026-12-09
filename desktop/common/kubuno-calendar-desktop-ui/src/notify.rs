//! Native desktop notifications for the reminder worker: a balloon from a notification-area icon
//! (`kubuno_desktop::NotifyIcon`, Windows Forms' `NotifyIcon.ShowBalloonTip`). An icon lives on the thread that
//! created it, so the worker thread keeps its own.

use kubuno_desktop::NotifyIcon;

thread_local! {
    /// The worker thread's notification-area icon, created on its first reminder.
    static ICON: NotifyIcon = NotifyIcon::new().text("Kubuno Agenda");
}

/// Start the reminder worker (web `CalendarNotificationWorker`): a background thread that, every minute, fetches
/// the upcoming events of `doc`, checks which reminders fall due, and pops a native notification for each new
/// one - honouring the user's notifications mode (`off` / `in_app` / `desktop`). Detached; it ends with the
/// process. `offset_minutes` is the local-zone offset (for the notification time), `fr` the UI language.
pub fn start_worker(doc: String, offset_minutes: i32, fr: bool) {
    std::thread::spawn(move || {
        let mut fired: std::collections::HashSet<String> = std::collections::HashSet::new();
        loop {
            run_cycle(&doc, offset_minutes, fr, &mut fired);
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    });
}

fn run_cycle(doc: &str, offset_minutes: i32, fr: bool, fired: &mut std::collections::HashSet<String>) {
    use kubuno_calendar_desktop_common::{live, reminders};
    let settings = live::fetch_calendar_settings().unwrap_or_default();
    let mode = settings.get("notifications_mode").map(|v| v.as_string()).unwrap_or_else(|| "in_app".to_string());
    if mode == "off" {
        return;
    }
    let only_accepted = settings.get("notify_only_if_accepted").map(|v| v.as_bool()).unwrap_or(false);

    let now = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(_) => return,
    };
    let today = kubuno_calendar_core::date::Date::from_days(now.div_euclid(86_400));
    let until = kubuno_calendar_core::date::Date::from_days(today.to_days() + 8);
    let events = match live::fetch_events(doc, today, until) {
        Ok(e) => e,
        Err(_) => return,
    };
    for d in reminders::due_reminders(&events, now, 60, only_accepted) {
        if fired.insert(d.key.clone()) {
            let body = reminders::reminder_body(&d, offset_minutes, fr);
            ICON.with(|icon| icon.show_balloon_tip(&d.title, &body, 10_000));
        }
    }
}

