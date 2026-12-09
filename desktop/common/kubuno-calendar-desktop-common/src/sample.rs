//! An offline sample dataset, so the app (and the captures/tests) can render a full month without a server.
//! The base events sit in October 2026 ([`events_around`] moves them near any date) and exercise the month grid: single timed events, overlapping events, a
//! one-day all-day event and a multi-day banner that crosses a week boundary.

use std::collections::BTreeMap;

use kubuno_calendar_core::date::Date;
use kubuno_calendar_core::model::{Calendar, EventInstance};

/// Two sample calendars (`cal_type = personal`).
pub fn calendars() -> Vec<Calendar> {
    let mk = |id: &str, name: &str, color: &str, default: bool| Calendar {
        id: id.into(),
        owner_id: "me".into(),
        name: name.into(),
        description: None,
        color: color.into(),
        cal_type: "personal".into(),
        is_default: default,
        is_visible: true,
        is_public: false,
        timezone: "Europe/Paris".into(),
        caldav_token: String::new(),
        subscription_url: None,
        last_synced_at: None,
        created_at: String::new(),
        updated_at: String::new(),
        my_permission: Some("owner".into()),
        extra: BTreeMap::new(),
    };
    vec![
        mk("work", "Work", "#1a73e8", true),
        mk("perso", "Personal", "#0b8043", false),
    ]
}

fn event(id: &str, cal: &str, title: &str, start: &str, end: &str, all_day: bool, color: &str) -> EventInstance {
    EventInstance {
        id: id.into(),
        event_id: id.into(),
        calendar_id: cal.into(),
        owner_id: "me".into(),
        title: title.into(),
        description: None,
        location: None,
        url: None,
        starts_at: start.into(),
        ends_at: end.into(),
        all_day,
        is_recurring: false,
        rrule: None,
        status: "confirmed".into(),
        visibility: "public".into(),
        busy: Some(true),
        timezone: None,
        ical_uid: id.into(),
        etag: String::new(),
        color: Some(color.into()),
        reminders: vec![],
        my_status: None,
        guests_can_modify: None,
        guests_can_invite: None,
        guests_can_see_guests: None,
        extra: BTreeMap::new(),
    }
}

/// The sample events for October 2026 (UTC instants, as the server stores them).
pub fn events() -> Vec<EventInstance> {
    vec![
        // A week of standups (one timed chip a day, Mon–Fri of the 12th–16th).
        event("e1", "work", "Standup", "2026-10-12T07:00:00Z", "2026-10-12T07:15:00Z", false, "#1a73e8"),
        event("e2", "work", "Standup", "2026-10-13T07:00:00Z", "2026-10-13T07:15:00Z", false, "#1a73e8"),
        event("e3", "work", "Standup", "2026-10-14T07:00:00Z", "2026-10-14T07:15:00Z", false, "#1a73e8"),
        // Two overlapping meetings on the same day (so a day shows several chips + « +N »).
        event("e4", "work", "Design review", "2026-10-14T13:00:00Z", "2026-10-14T14:00:00Z", false, "#9334e6"),
        event("e5", "work", "1:1 with Sam", "2026-10-14T13:30:00Z", "2026-10-14T14:30:00Z", false, "#e8710a"),
        event("e6", "perso", "Dentist", "2026-10-14T15:00:00Z", "2026-10-14T15:45:00Z", false, "#0b8043"),
        event("e7", "perso", "Pick up kids", "2026-10-14T16:00:00Z", "2026-10-14T16:30:00Z", false, "#d93025"),
        // A one-day all-day event.
        event("e8", "perso", "Birthday", "2026-10-09T00:00:00Z", "2026-10-09T23:59:59Z", true, "#f09300"),
        // A multi-day banner that crosses the week boundary (Thu 15th → Mon 19th).
        event("e9", "work", "Conference", "2026-10-15T00:00:00Z", "2026-10-19T23:59:59Z", true, "#4D38DB"),
        // A late-month timed event.
        event("e10", "work", "Sprint demo", "2026-10-28T14:00:00Z", "2026-10-28T15:00:00Z", false, "#1a73e8"),
    ]
}

/// Shifts the date part of a `YYYY-MM-DDT...` instant by `days`; anything unparsable is left untouched.
fn shift_instant(s: &str, days: i64) -> String {
    match s.get(..10).and_then(Date::parse) {
        Some(d) => format!("{}{}", d.add_days(days).iso(), &s[10..]),
        None => s.to_string(),
    }
}

/// The sample events moved (by whole weeks, so the weekday layout is kept) so that the busiest day of the
/// dataset (Wednesday 2026-10-14) falls in the week of `anchor`. The fixed October dates would otherwise
/// leave the month view empty whenever the app opens on any other month.
pub fn events_around(anchor: Date) -> Vec<EventInstance> {
    let pivot = Date { year: 2026, month: 10, day: 14 };
    let weeks = (anchor.days_since(pivot) as f64 / 7.0).round() as i64;
    let shift = weeks * 7;
    events()
        .into_iter()
        .map(|mut e| {
            e.starts_at = shift_instant(&e.starts_at, shift);
            e.ends_at = shift_instant(&e.ends_at, shift);
            e
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_is_well_formed() {
        assert_eq!(calendars().len(), 2);
        let evs = events();
        assert!(evs.iter().any(|e| e.all_day));
        assert!(evs.iter().filter(|e| !e.all_day).count() >= 5);
    }

    #[test]
    fn events_follow_the_anchor_month() {
        let anchor = Date::new(2026, 12, 9).expect("d");
        let evs = events_around(anchor);
        assert_eq!(evs.len(), events().len());
        // Every event lands in the anchor's month, and the weekday of each one is unchanged.
        for (moved, orig) in evs.iter().zip(events()) {
            let d = Date::parse(&moved.starts_at[..10]).expect("moved date");
            assert_eq!((d.year, d.month), (2026, 12), "{}", moved.title);
            let o = Date::parse(&orig.starts_at[..10]).expect("orig date");
            assert_eq!(d.weekday_mon0(), o.weekday_mon0());
            assert_eq!(&moved.starts_at[10..], &orig.starts_at[10..]);
        }
        // Anchored on the base date itself nothing moves.
        let base = events_around(Date::new(2026, 10, 14).expect("d"));
        assert_eq!(base[0].starts_at, events()[0].starts_at);
    }
}
