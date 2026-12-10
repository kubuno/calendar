//! Demo mode (`KUBUNO_DEMO_MODE=1`, set by the core on a public demo instance).
//!
//! In the demo nothing may make the server fetch an address chosen by a tester:
//!
//! * remote `.ics` subscriptions (create / refresh) and the free-text place
//!   search sent to the public geocoder are refused with HTTP 403
//!   `DEMO_DISABLED` ([`is_blocked`], enforced by [`demo_guard`]);
//! * the hourly subscription sync is not started (see `main.rs`);
//! * every user gets, on first access, two fictional calendars with a handful
//!   of sample events and a weather location ([`ensure_demo_data`], idempotent).
//!
//! Invitation e-mails are published to the Mail module as events; the Mail
//! module in demo mode delivers them inside the demo only.

use std::{collections::HashSet, sync::Mutex};

use axum::{
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Duration, NaiveTime, Utc};
use kubuno_db::params;
use serde_json::json;
use uuid::Uuid;

use crate::{
    errors::Result,
    middleware::CalendarUser,
    models::{calendar::CreateCalendarDto, event::CreateEventDto},
    services::{calendar_service::CalendarService, event_service::EventService},
    state::AppState,
};

/// Message shown by every refusal.
pub const DEMO_DISABLED_MESSAGE: &str = "Disabled in the demo";

/// Users whose sample data was checked during this process lifetime.
static SEEDED: Mutex<Option<HashSet<Uuid>>> = Mutex::new(None);

/// `true` when the demo forbids `method path` (as routed by the module).
pub fn is_blocked(method: &Method, path: &str) -> bool {
    let p = path
        .strip_prefix("/api/v1/calendar")
        .or_else(|| path.strip_prefix("/calendar").filter(|r| r.starts_with('/')))
        .unwrap_or(path);
    if p == "/calendars/subscribe" {
        return true;
    }
    if *method == Method::POST {
        if let Some(rest) = p.strip_prefix("/calendars/") {
            let mut parts = rest.split('/');
            let _id = parts.next();
            if parts.next() == Some("refresh") {
                return true;
            }
        }
    }
    // Free text sent to a public geocoding service.
    p == "/weather/geocode"
}

/// Layer (placed behind authentication) refusing the requests of [`is_blocked`]
/// and preparing the sample data of the signed-in user. A no-op outside the demo.
pub async fn demo_guard(State(state): State<AppState>, req: Request<Body>, next: Next) -> Response {
    if !state.settings.demo_mode {
        return next.run(req).await;
    }
    if is_blocked(req.method(), req.uri().path()) {
        tracing::info!(method = %req.method(), path = %req.uri().path(), "Demo mode: request refused");
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": "DEMO_DISABLED",
                "message": DEMO_DISABLED_MESSAGE,
                "demo": true,
            })),
        )
            .into_response();
    }
    if let Some(user) = req.extensions().get::<CalendarUser>().cloned() {
        ensure_demo_data(&state, &user).await;
    }
    next.run(req).await
}

/// Deterministic calendar id: two concurrent first accesses collide on the
/// primary key, so only one of them seeds.
fn demo_calendar_id(user_id: Uuid, which: u128) -> Uuid {
    Uuid::from_u128(user_id.as_u128() ^ (0x6b75_6275_6e6f_2d64_656d_6f2d_6361_6c00 + which))
}

/// Creates the sample calendars and events of a user who has none. Failures
/// are logged: sample data must never block the calendar.
pub async fn ensure_demo_data(state: &AppState, user: &CalendarUser) {
    {
        let mut guard = match SEEDED.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let set = guard.get_or_insert_with(HashSet::new);
        if !set.insert(user.id) {
            return;
        }
    }
    if let Err(e) = seed(state, user).await {
        tracing::warn!(error = %e, user_id = %user.id, "Demo calendar data not created");
    }
}

async fn seed(state: &AppState, user: &CalendarUser) -> Result<()> {
    let count_expr = state.db.backend().count_bigint("*");
    let n: i64 = state
        .db
        .fetch_scalar(
            &format!("SELECT {count_expr} FROM calendar.calendars WHERE owner_id = $1"),
            params![user.id],
        )
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Demo calendar lookup failed");
            e
        })?;
    if n > 0 {
        return Ok(());
    }
    let instance = state.instance();
    let personal = CalendarService::create(
        user.id,
        CreateCalendarDto {
            id: Some(demo_calendar_id(user.id, 0)),
            name: "Personnel".into(),
            description: Some("Agenda fictif de la démo".into()),
            color: Some("#4D38DB".into()),
            cal_type: None,
            timezone: Some("Europe/Paris".into()),
            is_public: Some(false),
        },
        &instance,
        &state.db,
    )
    .await?;
    let team = CalendarService::create(
        user.id,
        CreateCalendarDto {
            id: Some(demo_calendar_id(user.id, 1)),
            name: "Équipe".into(),
            description: Some("Réunions d'équipe fictives".into()),
            color: Some("#0F9D8A".into()),
            cal_type: None,
            timezone: Some("Europe/Paris".into()),
            is_public: Some(false),
        },
        &instance,
        &state.db,
    )
    .await?;

    let today = Utc::now().date_naive().and_time(NaiveTime::MIN).and_utc();
    for s in SAMPLE_EVENTS {
        let cal = if s.team { team.id } else { personal.id };
        let starts = today + Duration::days(s.day) + Duration::minutes(s.start_min);
        let ends = starts + Duration::minutes(s.minutes);
        let dto = event_dto(cal, s, starts, ends);
        if let Err(e) = EventService::create(user.id, dto, &state.db).await {
            tracing::warn!(error = %e, title = s.title, "Demo event not created");
        }
    }

    // One weather location so the weather widget has something to show.
    let has_loc: i64 = state
        .db
        .fetch_scalar(
            &format!("SELECT {count_expr} FROM calendar.weather_locations WHERE user_id = $1"),
            params![user.id],
        )
        .await
        .unwrap_or(1);
    if has_loc == 0 {
        if let Err(e) = state
            .db
            .execute(
                "INSERT INTO calendar.weather_locations
                     (id, user_id, name, latitude, longitude, timezone, is_default, sort_order)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                params![kubuno_db::new_id(), user.id, "Paris", 48.8566_f64, 2.3522_f64, "Europe/Paris", true, 0_i32],
            )
            .await
        {
            tracing::warn!(error = %e, "Demo weather location not created");
        }
    }
    tracing::info!(user_id = %user.id, "Demo calendars created");
    Ok(())
}

fn event_dto(calendar_id: Uuid, s: &Sample, starts_at: DateTime<Utc>, ends_at: DateTime<Utc>) -> CreateEventDto {
    CreateEventDto {
        id: None,
        calendar_id,
        title: s.title.to_string(),
        description: s.description.map(str::to_string),
        location: s.location.map(str::to_string),
        url: None,
        starts_at,
        ends_at,
        all_day: Some(s.all_day),
        timezone: Some("Europe/Paris".to_string()),
        color: None,
        rrule: s.rrule.map(str::to_string),
        reminders: None,
        status: None,
        visibility: None,
        busy: Some(!s.all_day),
        attendees: None,
        guests_can_modify: None,
        guests_can_invite: None,
        guests_can_see_guests: None,
    }
}

struct Sample {
    team: bool,
    /// Days from today (UTC midnight).
    day: i64,
    /// Minutes after midnight UTC.
    start_min: i64,
    minutes: i64,
    all_day: bool,
    title: &'static str,
    description: Option<&'static str>,
    location: Option<&'static str>,
    rrule: Option<&'static str>,
}

const SAMPLE_EVENTS: &[Sample] = &[
    Sample { team: true, day: 0, start_min: 8 * 60 + 30, minutes: 30, all_day: false,
        title: "Point d'équipe", description: Some("Tour de table hebdomadaire (exemple)."),
        location: Some("Salle Horizon"), rrule: Some("FREQ=WEEKLY") },
    Sample { team: false, day: 0, start_min: 11 * 60 + 30, minutes: 90, all_day: false,
        title: "Déjeuner avec Marion", description: None,
        location: Some("Café de la Place"), rrule: None },
    Sample { team: true, day: 1, start_min: 13 * 60, minutes: 90, all_day: false,
        title: "Atelier design", description: Some("Maquettes de la nouvelle page d'accueil."),
        location: Some("Visioconférence"), rrule: None },
    Sample { team: false, day: 2, start_min: 0, minutes: 24 * 60, all_day: true,
        title: "Journée de formation", description: Some("Formation fictive, sans lien réel."),
        location: None, rrule: None },
    Sample { team: true, day: 3, start_min: 9 * 60, minutes: 60, all_day: false,
        title: "Revue de projet", description: Some("Avancement du trimestre (données d'exemple)."),
        location: Some("Salle Horizon"), rrule: None },
    Sample { team: false, day: 5, start_min: 17 * 60, minutes: 180, all_day: false,
        title: "Dîner d'anniversaire", description: Some("Réservation au nom de Dupont, example.com."),
        location: Some("12 rue des Lilas"), rrule: None },
    Sample { team: true, day: -2, start_min: 15 * 60, minutes: 60, all_day: false,
        title: "Rétrospective", description: None, location: None, rrule: None },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outbound_operations_are_refused() {
        for (m, p) in [
            (Method::POST, "/calendars/subscribe"),
            (Method::POST, "/calendars/abc/refresh"),
            (Method::GET, "/weather/geocode"),
            (Method::POST, "/api/v1/calendar/calendars/subscribe"),
        ] {
            assert!(is_blocked(&m, p), "{m} {p} should be refused");
        }
    }

    #[test]
    fn everyday_calendar_stays_open() {
        for (m, p) in [
            (Method::GET, "/calendars"),
            (Method::POST, "/calendars"),
            (Method::PATCH, "/calendars/abc"),
            (Method::GET, "/calendars/abc/export"),
            (Method::POST, "/events"),
            (Method::POST, "/import"),
            (Method::GET, "/weather/forecast"),
            (Method::GET, "/instance-policy"),
        ] {
            assert!(!is_blocked(&m, p), "{m} {p} should stay open");
        }
    }

    #[test]
    fn calendar_ids_are_stable_and_distinct() {
        let a = Uuid::new_v4();
        assert_eq!(demo_calendar_id(a, 0), demo_calendar_id(a, 0));
        assert_ne!(demo_calendar_id(a, 0), demo_calendar_id(a, 1));
        assert_ne!(demo_calendar_id(a, 0), demo_calendar_id(Uuid::new_v4(), 0));
    }
}
