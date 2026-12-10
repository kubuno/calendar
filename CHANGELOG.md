# Changelog

All notable changes to **kubuno-calendar** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/). Entries are added under
`[Unreleased]` **as the change is made**; `_tools/release.sh` stamps them under the version
number at release time, and CI publishes that section as the GitHub Release notes.

## [Unreleased]

## [0.1.11] - 2026-12-10

### Added

- **Demo mode** (`KUBUNO_DEMO_MODE=1`, set by the core on a public demo). Subscribing to or refreshing a remote calendar and the online place search of the weather settings are refused with HTTP 403 ("Disabled in the demo"), the hourly subscription sync is not started, and the interface explains why. Every user gets, on first access, two fictional calendars with sample events and a weather location.

### Security

- Remote calendar subscriptions now check the resolved address of the feed host and of every redirect target (private, loopback, link-local, carrier-grade NAT and IPv6 unique-local ranges are refused, IPv6 literals included) and connect to the address that was checked, which closes DNS rebinding.

### Changed

- **Linux and macOS desktop app: reminder notifications and iCalendar import/export dialogs now work** through the framework's system services (notification daemon or `UNUserNotificationCenter`, file chooser portal or `NSOpenPanel`); no change in the app itself. Needs `kubuno-desktop` 0.1.13-alpha or later.

### Fixed
- `build_kbpkg.sh` no longer fails on Windows (Git Bash) with "Système non pris en charge : Windows_NT": the `OS` environment variable that Windows sets is now recognised (as are MINGW/MSYS/Cygwin `uname` values) and maps to the `windows` target.

## [0.1.10] - 2026-12-10

### Added

- Desktop: **Kubuno Calendar opens its real window on Linux and macOS.** The views, controls and resources of the Windows app now live in a portable crate (`desktop/common/kubuno-calendar-desktop-ui`) shared by the three entry points, and run on the Kubuno desktop framework's own window host (X11, Wayland, AppKit with the native traffic lights and menu bar). `--text` keeps the text interface, which is also shown when no display server is reachable. Linux and macOS read the local date and time zone. Not available there yet: reminder notifications (logged only) and the system file dialogs of the iCalendar import and export, which arrive with the framework's platform services.

- Desktop: Linux and macOS apps (`kubuno-calendar-desktop`), entry points running the portable app with its text interface. It prints the month grid and an agenda of the coming days (`--days N`) from the offline sample (`--sample`) or from a calendar of the server (`--doc <calendar-id>`, through the desktop shell's token broker). Both are listed in `Kubuno.Calendar.slnx`.

### Changed

- The desktop apps build on the Kubuno desktop framework 0.1.12-alpha: colour emoji on macOS and Linux, and an emoji no longer makes its line taller.
- Desktop: build on kubuno-desktop 0.1.11-alpha. On macOS the traffic lights are now centred in the title band and the application menu is named "Kubuno Calendar".

- Desktop: the Windows app's library crate was replaced by `kubuno-calendar-desktop-ui` (in `desktop/common`, listed in `Kubuno.Calendar.slnx`); the Windows executable keeps only its clock, splash screen and manifest. Behaviour on Windows is unchanged.

### Fixed

- Desktop month view: the "+N" overflow label of a busy day no longer lands on the next week's date number; fewer chips are shown when the cell is short so the label stays inside its cell.

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- Editing an event and changing its end (or start) time no longer blanks the screen with "Invalid time value"; unparseable times are ignored or reported as a validation error instead of crashing the editor (GitHub issue #1).

- **Desktop: French period titles no longer title-cased.** The toolbar now reads "Semaine du 7 décembre 2026" and "Lundi 7 décembre 2026" instead of "Semaine Du 7 Décembre 2026"; English titles are unchanged.

- **Desktop: labels no longer truncated with "…" in the toolbar and sidebar.** The "Today" button, the previous/next arrows, "Add a location" and "New booking page" are now wide enough in French and English, and the empty booking list is shown in the UI language ("Aucun planning") when running offline.

### Added

- The Windows desktop app now shows the Kubuno splash screen at startup, with progress steps in the UI language (`--no-splash` or `KUBUNO_NO_SPLASH=1` turn it off).

### Changed
- Visual Studio web projects (`.esproj`) now reference `Kubuno.Web.Sdk` 1.0.2, the version shipped with the Kubuno Visual Studio extension, which removes the MSB4240 conflicting-version warning when building a solution.
- Rust projects now build with `Kubuno.Rust.Sdk` 1.1.2, which fixes the workspace build arguments being passed to cargo as a single argument.
- Desktop app built on kubuno-desktop 0.1.10-alpha: the ribbon's inline galleries now shrink before groups fold, and colour glyphs are drawn by the shared renderer. The splash screen is centred on the screen.

- **Desktop framework updated to `desktop-v0.1.7-alpha`, the portable framework.** No behaviour change for the Calendar desktop app.
- **Desktop: the import and export dialogs are now the modern Explorer file dialogs, and reminders use the shared notification icon.** Importing and exporting an `.ics` file opens the same Explorer-style dialogs as the rest of Kubuno (quick access, search, the current Windows look) instead of the legacy dialog, and reminder balloons now come from the framework's shared notification-area icon.
- **Desktop framework updated to `desktop-v0.1.6-alpha`**, which provides the shared file dialogs and the
  notification-area icon used above.
- **Desktop framework updated to `desktop-v0.1.5-alpha`: the Calendar desktop app uses less memory.** The framework
  now bounds the Direct2D image and icon caches and shares one HTTP client across all accounts instead of building a
  new TLS stack per sign-in, so the app keeps less in RAM.
- **Desktop framework updated to `desktop-v0.1.4-alpha`.** The Visual Studio view designer now tags each control
  on its design surface with its type and `x:Name`, and draws the hover outline with the same geometry as the
  selection outline (differing only by colour), so controls in a `.kbview` can be told apart.
- **Desktop: emoji in colour.** Desktop app built on kubuno-desktop 0.1.8-alpha: emoji are drawn in colour.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **The Visual Studio solution shows the shared calendar engine and mirrors the folders on disk.**
  `Kubuno.Calendar.slnx` now lists `common/core` (`kubuno-calendar-core`, the engine the server and the desktop app
  share) as the project `Kubuno.Calendar.Core` under a **Common** folder, so it can be opened, built and tested from
  Visual Studio; the two desktop projects are filed under **Desktop/Common** and **Desktop/Windows**, like their
  folders, instead of one flat Desktop folder.
- **The Visual Studio solution lists the desktop projects.** `Kubuno.Calendar.slnx` now sets the Rust project type
  on the two desktop projects (Common and Windows); without it the local master multi-repository solution failed to
  load ("ProjectType '' not found") and Visual Studio showed nothing.

### Removed

- **The round dot at the start of the current-time line** (web and desktop). The week and day views (and the
  embeddable mini panel on the web) drew a small red dot where the "now" line meets the day column; it has
  been removed on request. The red line and the time label in the hour gutter are unchanged.

### Added

- **Desktop Calendar: reminder notifications.** A background worker (web `CalendarNotificationWorker`) checks
  the upcoming events every minute and raises a native desktop notification when an event's reminder falls due
  (within a ±1-minute window, de-duplicated), honouring the user's notifications mode (off / in-app / desktop).
  The reminder-due logic is unit-tested; the notification is shown through the notification-area balloon
  (`Shell_NotifyIcon`, the mechanism the Kubuno desktop shell uses).

- **Desktop Calendar: the settings page.** A settings gear in the toolbar (web module header gear →
  `/calendar/user-settings`) opens the per-user preferences (web `CalendarSettingsPage` / `ModuleSettingsForm`),
  grouped Region / Events / Notifications / Display: time format, week start, default view, default duration and
  reminder, speedy meetings, notifications mode and sound, show weekends/week numbers, dim past events and
  keyboard shortcuts. The current values are loaded from the resolved module config
  (`GET /modules/calendar/config`) and changes are persisted as user preferences (`PATCH /me`); a setting
  round-trip is proven live. (A representative subset of the manifest's settings is shown; the work schedule,
  holiday calendars and secondary timezone are later increments.)

- **Desktop Calendar: the sidebar weather forecast.** The sidebar's « Météo » section now shows today's
  forecast for the saved default location (the place name, the condition and the high/low temperatures, plus the
  precipitation probability when notable) and « Ajouter un lieu » opens a dialog to search the geocoder for a
  city and save it as a weather location (web `CalendarWeatherWidget` / `WeatherSettings`). Wired to the weather
  REST API (`/calendar/weather/geocode`, `/locations`, `/forecast`); the add-location + forecast round-trip is
  proven live against the server.

- **Desktop Calendar: the scheduling / booking pages.** The sidebar gains a « Pages de réservation » section
  that lists the owner's bookable appointment schedules and a « Nouveau planning » entry (web
  `CalendarSidebarBody` / the `/calendar/scheduling` page), plus a full appointment-schedule editor (web
  `AppointmentScheduleEditor.tsx`): a two-pane page with a settings pane - a title, the appointment duration,
  the weekly availability (per weekday, a time range), the time zone, the scheduling window (rolling vs fixed
  dates, max days ahead, minimum notice), the booked-appointment settings (buffer, max per day, guests may
  invite) and the target calendar, then a second step for the location/conferencing, description and email
  reminders - and a live week-availability preview that mirrors the chosen ranges. Create and configure are
  wired to the appointment REST API (`/calendar/appointment-schedules`, create/update/list/get/delete) and the
  round-trip is proven live against the server. (First increment: the weekly editor manages one range per
  weekday - extra ranges and date-specific overrides on an existing schedule are preserved untouched - and the
  custom booking-form-field builder is not yet ported.)

- **Desktop Calendar: the sidebar is laid out more compactly** so the weather, moon and booking sections fit a
  short window without being pushed below the fold.

- **Desktop Calendar: CalDAV access.** The sidebar's « Gérer » menu gains « CalDAV… » (web
  `CalendarCalDavSettings.tsx`): a dialog showing the CalDAV connection details to sync the calendars with
  Apple Calendar, Thunderbird, Android (DAVx5), Windows, etc. - the main endpoint (server URL + username,
  read from `GET /api/v1/me`), and, per calendar, its CalDAV URL built from the calendar's token. Display
  only; verified the built URLs are live (the CalDAV endpoint answers PROPFIND/OPTIONS for the token shown).

- **Desktop Calendar: share a calendar.** The sidebar's « Gérer » menu gains « Partager… » (web
  `CalendarShareModal.tsx`): a dialog to share the calendar with other Kubuno users (read / write) via a
  directory search, to list and revoke the existing shares, and to publish a public read-only `.ics` link
  (toggle + the feed URL). Each action calls the calendar REST API directly (`/calendars/:id/share`,
  `/shares`, `/users/search`, `PATCH { is_public }`) and refreshes in place. Round-trips proven live
  (public toggle on/off with the feed served, share/unshare of a second user with its name resolved).

- **Desktop Calendar: import and export `.ics`.** The sidebar's « Gérer » menu gains « Importer .ics… » and
  « Exporter (.ics) » (web `CalendarImportModal.tsx` / the export download). Import opens a native file picker,
  reads the chosen iCalendar file and uploads its events to the calendar (`POST /calendar/import`, preserving
  each event's UID so re-imports update rather than duplicate); the list then refreshes. Export downloads the
  calendar's iCalendar document (`GET /calendar/calendars/:id/export`) and saves it where the user chooses.
  Both proven live against the server (a probed event imported, verified in the re-export, then removed).

- **Desktop Calendar: subscribe to an external calendar.** A « Gérer » menu in the sidebar offers « S'abonner à
  un agenda… » (web `CalendarSubscribeModal.tsx`): a name and an .ics feed URL are posted to
  `POST /calendar/calendars/subscribe`, which mirrors the feed as a new read-only subscription calendar that
  then appears in the sidebar. Proven live.

- **Desktop Calendar: the Year view.** A new « Année » view in the switcher shows the twelve months of the
  year as a 4×3 grid of mini-months (web `YearView.tsx`): each with its name (in the accent colour for the
  current month) and event count, a weekday row, and the days with today as a filled accent disc and up to
  three colour dots per day for the events on it. Clicking a day opens that Day, clicking a month name opens
  that Month. The whole year's events are fetched for the density dots. Faithful to the web in light and dark.

- **Desktop Calendar: event search.** A search field in the toolbar filters the events (title, description or
  location) over a ±1-year window and shows the matches in a results list (web `SearchResultsView.tsx`) - a
  count, then each result with a colour dot, its title and the day + time - replacing the current view while a
  query is typed. Clicking a result opens that event's Day. Hidden calendars are excluded. Light and dark.

- **Desktop Calendar: the sidebar's Moon, Weather and Booking sections.** Below the calendars, the sidebar now
  shows a « Lune » row with today's moon drawn to its phase and its name + illuminated percentage (from the
  shared core's moon maths), a « Météo » section with an « Ajouter un lieu » link, and a « Pages de réservation »
  section - matching the web `CalendarSidebarBody`. (The full weather forecast widget and the booking/scheduling
  page are later increments.)

- **Desktop Calendar: the left sidebar (mini-month + calendars).** A sidebar now sits left of the views,
  matching the web `CalendarSidebarBody.tsx`: a mini-month navigator (`CalendarMiniPanel`) with ‹ › month
  arrows, the weekday row and round day cells (today a filled accent circle, other-month days dimmed), and the
  « Mes agendas » list where each calendar has a colour-tinted checkbox and its name. Clicking a day in the
  mini-month moves the main view's date; toggling a calendar's checkbox hides or shows its events across the
  Month, Week and Day views (a `hidden_calendars` filter). Faithful to the web in light and dark.

- **Desktop Calendar: live server connection (`--doc`).** Opening a calendar with `--doc <calendar-id>` now
  loads its real events from the server (`GET /calendar/events`) over the Kubuno desktop shell's token broker -
  the app borrows access tokens from the shell and never holds a password. The visible month's window is
  (re)fetched on open and on every navigation, so the desktop shows exactly what the web shows for the same
  calendar (recurring series expanded by the server, multi-day and all-day events, locations). Without `--doc`
  the app still renders the offline sample.

- **Desktop Calendar: the event editor (create and edit).** A « New event » button and double-clicking a day
  or an event open an editor dialog - title, all-day, start/end date and time, a recurrence preset (none /
  daily / weekly / monthly / yearly), the scope when editing a recurring series (this / this and following /
  all), a location and a description - matching the web editor's fields and look in both light and dark. Save
  writes to the calendar REST API over the broker (`POST` to create, `PATCH` to edit, with the recurring
  scope/occurrence) off the UI thread, and the view re-fetches.

- **Desktop Calendar: guests and guest permissions.** The editor's right column now has an « Invités » field
  (type an e-mail, « Ajouter ») with the invited addresses listed and removable, and the « Autorisations des
  invités » toggles (modify the event / invite others / see the guest list, with the web's defaults). Guests
  and permissions are sent on create (`attendees` + the three flags) and round-trip to the server, proven in
  light and dark. **Editing an existing event's guests** works too: opening the editor loads the current
  guests, and on save the added/removed e-mails are reconciled through the attendee API
  (`POST`/`DELETE /calendar/events/:id/attendees`, the organizer always kept), proven live.

- **Desktop Calendar: event reminders.** The editor now has a « Rappels » section matching the web
  `RemindersField.tsx`: each reminder is a method dropdown (Notification / E-mail) and an offset dropdown
  (5 / 10 / 15 / 30 min, 1 / 2 h, 1 day before), with a remove button and an « Ajouter un rappel » link; a new
  event starts with one notification 10 minutes before. The reminders round-trip to the server
  (`reminders: [{ type, minutes_before }]`), proven in light and dark.

- **Desktop Calendar: the calendar picker and the event colour picker.** The editor now has an « Agenda »
  dropdown listing the writable calendars (the default one preselected, or the event's own on edit) and a
  « Couleur » row of swatches - the calendar's own colour (the default) followed by the fixed event palette,
  with a ring on the selected one - matching the web. Choosing a calendar moves the event there; choosing a
  swatch sets the event colour (and the first « default » swatch clears it). Both round-trip to the server
  (`calendar_id` and `color`/`clear_color`), proven in light and dark.

- **Desktop Calendar: the custom-recurrence dialog.** Choosing « Personnalisé… » in the recurrence field opens
  a full RRULE builder matching the web `RecurrenceCustomDialog.tsx`: « Répéter tous les N jour/semaine/mois/an »,
  the weekly weekday toggles (Monday first), the monthly « by day of the month / by weekday rank » choice, and
  the « Se termine » rule (Never / on a date / after N occurrences), with a live French summary of the rule.
  The built RRULE round-trips to the server (e.g. `FREQ=WEEKLY;BYDAY=MO,WE`, expanded on every chosen weekday),
  and an existing custom rule is parsed back into the editor. Faithful to the web in both light and dark.

- **Shared calendar core (`kubuno-calendar-core`, `common/core`).** A platform-neutral, sans-IO Rust crate
  that ports the web app's pure logic so the desktop and mobile clients compute exactly the same results as
  the web: the civil-date and local wall-clock math, the month grid, the day/week overlap columns and the
  all-day banner stacking, the RRULE presets/custom round trip/humanizer, and the moon-phase computation.
  It is the foundation of the forthcoming native desktop Calendar app. Recurring series stay expanded on the
  server, as before.

- **Native desktop Calendar app, first increment (`desktop/`).** A new Cargo workspace for the native desktop
  app: the portable layer `desktop/common/kubuno-calendar-desktop-common` (launch options, calendar view
  state, offline sample dataset, platform extension points) and the Windows app
  `desktop/windows/kubuno-calendar` (`kubuno-calendar.exe`), whose window renders the **Month view** - the
  weekday header, the 4/5/6-week grid, all-day and multi-day banners, up to four timed events a day then
  « +N », the today marker and the moon phases - laid out by the shared core and faithful to the web in both
  light and dark themes. A navigation toolbar (Today, ‹ ›, the period title, the view switcher) matches the
  web. Rendering only for now (read-only, offline sample); the server-coupled editing comes in later increments.

- **Desktop Calendar: the Week, Day and Agenda views.** The app now also renders the **Day** and **Week** time
  grids (an hour gutter, the day header with the today marker, an all-day banner row, a scrollable 24-hour grid
  where overlapping events are laid out side by side, and the red « now » line) and the **Schedule / Agenda**
  view (one group per day with its all-day and timed events), switched from the toolbar's view switcher, all
  faithful to the web in light and dark. Rendering only (offline sample) for now.

### Changed

- **Desktop Calendar: the event editor is a two-column modal, like the web.** The editor now matches the web
  `EventEditor.tsx` layout - a full-width header (title, the date/time row, the all-day toggle and the
  recurrence field) above two columns: the left « details » column (location, calendar + colour, description)
  and a right column reserved for guests. The single stacked column had grown taller than the screen on a
  high-DPI display, pushing « Enregistrer » off-screen; the two columns keep it in view.

- **Desktop Calendar: the live network runs off the UI thread.** The live load and the create, edit and delete
  calls now run on a background thread and post their result back to the UI thread, so the window stays
  responsive during a request instead of blocking on the network.

- **Desktop Calendar: closer visual match to the web.** The Month, Week, Day and Agenda views were tuned to
  the web app's exact styling: events are now solid filled pills with white text and the proper corner radius
  (the time-grid blocks carry the web's thin white inner ring), the today marker is a filled accent circle,
  all-day banners get the darker pointed continuation tips, the time grid uses the web's hour/half-hour line
  weights and a red "now" pill, the moon markers show the real phase shape, the Agenda shows a date badge with
  filled cards, and the toolbar matches the web (a secondary Today button, circular arrows, and the view
  switcher as a dropdown). The Day/Week event blocks now show the title then the time range (and location)
  below it, like the web, and the Week/Day period titles read « Semaine du … » and « Mercredi 14 octobre
  2026 » as on the web.

- **The repository is organised by platform.** The server (its sources, migrations, tests and configuration
  example) moves to `server/` and the web frontend to `web/`, with their history, and `mobile/` is reserved
  for the mobile apps. The `.kbpkg` is unchanged (same files, same contents); the build script, the CI
  workflows, the Makefile and the Visual Studio solution follow.

## [0.1.9] - 2026-10-05

### Changed

- **Visual Studio solution versioned with the repository** (`Kubuno.Calendar.slnx`, generated by vskubuno, the naming of
  every Kubuno repository): the server is the project `Kubuno.Calendar.Server`, the frontend `Kubuno.Calendar.Web`, in
  the solution folders Server, Libraries and Frontend, with the shared launch profile "Calendar (Kubuno Core + browser)".
  The crate and npm names do not change.

- **Runs on PostgreSQL, MySQL/MariaDB or SQLite.** The module now talks to the
  database through the shared `kubuno-db` foundation, so an administrator can
  pick the engine in configuration (`database.engine`) and the same build
  connects to whichever is named - no per-engine binary. The delta-sync layer
  (the local-first pull for calendars, events and time blocks) moved off
  PostgreSQL sequences and triggers onto a portable, application-driven change
  journal; array columns (event exception dates and cross-module links, time
  block weekdays) are stored as JSON arrays; and time-of-day columns round-trip
  identically on the three engines. Existing PostgreSQL installations migrate in
  place.

### Security

- **Meeting polls, bookings and RSVP answers are validated.** A public poll answer
  can no longer name a time slot of another poll (which allowed overwriting
  someone's vote there), must carry a valid e-mail address and a known
  availability, and is refused once the poll is closed or expired. The public
  poll page no longer shows voters' e-mail addresses. A signed-in voter always
  votes under their own address. Public booking fields (name, e-mail, note,
  answers) and RSVP comments now have size limits.

- **Security fixes from the shared database layer (kubuno-db 0.9.0).** The
  database password can no longer appear in a log through the debug output of
  the database settings.

- **Input validation library updated.** The version in use carried
  RUSTSEC-2024-0421 through its domain-name parser, which accepted Punycode
  labels that decode to plain ASCII - a mismatch an attacker can use to make two
  different names look like one.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **Database migrations keep the same checksum on every OS.** The repository now
  pins line endings to LF (`.gitattributes`), so a checkout on Windows no longer
  turns SQL migrations, scripts, manifests or sources into CRLF. A database
  migrated by a Linux build is therefore no longer refused by a Windows or macOS
  build of the same version because its migration checksums differ.

## [0.1.8] - 2026-09-18

### Security

- **HTTP/2 layer updated to a patched release.** `h2` moves from 0.4.14 to
  0.4.19, closing a denial of service through unbounded empty DATA frames
  (RUSTSEC-2026-0258).
- **Error library updated to a patched release.** `anyhow` moves from 1.0.102
  to 1.0.104, closing an unsoundness in `Error::downcast_mut()`
  (RUSTSEC-2026-0190).
- **TLS library updated to a patched release.** The pinned `rustls` carried
  RUSTSEC-2026-0285 (medium). Every outbound HTTPS connection goes through it.

## [0.1.7] - 2026-09-18

### Changed

- **An event can carry labels, and can be given them while it is being
  created.** They are the instance's own labels - the ones that also go on a
  file, a note or a task - and they now have a line in the form beside the date
  and the location, in the quick card and in the full editor alike. Attaching
  them used to mean finding "Kubuno labels…" under other actions on an event
  that already existed; a new event had nowhere to put them. Chosen before the
  event exists, they are attached the moment it does, and a refusal there costs
  the labels, never the event.

- **The help behind a "?" is now a bubble that points at what it explains.** It
  was a white card on a white panel, which reads as more of the form rather than
  as an answer to the question just asked; it is now filled in the instance's
  accent with an arrow on whichever edge faces the control, at that control's
  own centre. It is the shared library's bubble, so every "?" in the product
  answers the same way.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **A description written with formatting or a mention is readable again on the
  event card.** The card edited it in a plain box while the full form used the
  rich editor, so a description that had been through the full form came back to
  the card as its own source - `<span class="…">` and all - and saving from
  there stored that. The card now uses the same editor, so the two forms show
  the same thing and a mention stays a mention. Copying an event or sending it
  by e-mail puts the words in the body, not the markup, and searching a
  description matches what was written rather than the tags around it.

### Changed

- **Typing `@` in the guest field reaches for a person.** One letter after it is
  now enough to be offered a list - the `@` has already said you are naming
  somebody rather than typing an address, so the usual two-letter wait no longer
  applies. What follows the `@` is what gets searched, and `@m` is no longer
  mistaken for an address: it stops raising the "this address is outside your
  organisation" notice, and pressing Enter on it no longer invites `@m`.

- **The "Invite" button is gone from both guest panels.** A suggestion is taken
  by choosing it and a typed address by pressing Enter; the button was a third
  way to do what two already did, and it took a quarter of the column to say so.
  The field now spans the full width.

### Added

- **An event and its video call share one title.** A meeting attached to an
  event used to take the event's name once, at creation, and then drift: rename
  the event and the meetings list still showed the old name. The two names are
  now the same name - change it in either place and the other follows, whether
  the change comes from this calendar, from the meetings list, or from another
  device. A small link mark sits beside the title to say so before you type, and
  taking the call off the event releases it: the meeting keeps the name its link
  was shared under, and stops following.

### Added

- **The quick card invites people the same way the full editor does.** It had
  its own plain address box and its own chips: no suggestions, no faces, no
  "optional", no clash warning - the same job done twice, an inch apart, and one
  of the two always behind. Both now use the same field and the same line, so
  what is true of one is true of the other.

- **"Other actions" in a window's title bar is an icon.** Two words wrapped onto
  a second line in that narrow strip and crowded the close button; the name now
  lives in the tooltip, where it costs no width. A menu bar rather than an
  ellipsis: three dots are almost no ink and read as a smudge on a coloured band
  at normal distance, and the button has to be findable without being hunted
  for.

- **A `Name <address>` string is understood as a name and an address.** It is the
  form every mail client copies, and the form a colleague pastes into a message.
  Stored whole it became an address nobody could write to and a name nobody
  could read. It is now split where the address lands - on the server - so an
  import, a script or another client gets the same treatment as the guest field,
  and a malformed one is refused rather than mangled.

- **Typing `@` in an event's description suggests people.** From whatever this
  instance can offer: its own accounts, and your contacts when that module is
  installed. Only in the description - in the guest field `@` is part of an
  address, and a title is a title.

- **Guests have faces.** A guest with an account shows their photo - on the
  suggestion, on the line and on the card - derived from the account rather than
  fetched, so a list of twenty names costs no extra request. A photo held by
  your contacts wins over it, being the one chosen for that person; an initial
  stands in when there is nothing, and also when a photo fails to load.

- **Writing to a guest uses the instance's own composer when it has one**,
  rather than handing you to an external mail client. Without a mail module the
  link keeps doing exactly what a link does.

- **A guest's card shows what the instance actually knows about them.** It was
  a name and an address. It now carries the directory's own profile - how the
  name is said, the pronouns asked for, where the person works from, the line
  they wrote about themselves, their unit - plus whatever other modules
  contribute: their job title, organisation and telephone from your contacts, a
  named link to their site. Nothing is invented and no empty row is drawn.
  (Gender and date of birth are deliberately not part of it, and never will be.)

- **The card's buttons come from the modules that can perform them.** Writing
  an e-mail is always there; chatting and starting a call appear when a module
  hosts them, and only for someone with an account - there is nobody to talk to
  behind an outside address. Opening the full contact sheet appears when
  contacts is installed. An instance without those modules simply shows fewer
  buttons rather than buttons that fail.

- **A guest who is already busy at that hour is flagged when you add them.**
  Checked per guest over the event's own window, for the guests whose calendar
  this instance can read. It is said on their line, in amber, and nothing is
  blocked: a clash is what makes an organiser move the hour, not an error to
  refuse.

- **Guest permissions, and they are enforced.** An organiser decides three
  things: whether guests may modify the event, invite other people, and see who
  else is invited. The defaults are the familiar ones - guests may invite and
  may see each other, and may not rewrite the event. Each is applied by the
  server: a guest allowed to modify can now actually edit the event (but not
  move it to someone else's calendar), one allowed to invite can add a name, and
  one kept from the guest list sees only the organiser and themselves rather
  than an empty list. The three checkboxes were on screen before, wired to
  nothing.

- **A guest whose availability cannot be shown says so.** A name on the list
  carries an asterisk when this instance cannot read that person's calendar -
  they have no account here, their agenda is not shared with you, or it does not
  publish its free time. The asterisk is explained once under the list, behind a
  question mark, rather than repeated on every line. Without it, the "Find a
  time" grid stays blank for that guest and blank reads as "free".

- **Clicking a guest opens their card**: photo, name, address, and what can
  actually be done from here - write to them, or look at when they are free.
  Nothing more: an action that opens a module this instance has not installed
  would be worse than an absent one.

- **A guest can be welcome without being required.** Mark a guest optional from
  the list and they are shown as such; the invitation itself carries it, so the
  distinction reaches their own calendar rather than stopping at yours. Only the
  organiser may set it - it is a statement about a guest, not an answer from
  them. Taking a name off the list stays with the organiser too: "invite others"
  adds people, it was never a licence to uninvite them.

- **The guest field suggests people as you type.** Colleagues from the instance
  directory, with their photo and name, and your own contacts when a module
  provides them; an address typed in full still invites anyone. A colleague
  found in both places appears once. When the directory is set to keep addresses
  private - the common case - the suggestion invites the ACCOUNT and the server
  resolves the address, so picking a colleague works without their mailbox ever
  reaching the browser.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **A day's entries are listed in the order of the day.** The grid draws four
  things - your events, booking-page availability, public holidays and the block
  you are dragging - and they were simply appended one list after another. Each
  was in order within itself, but the result was not: a 09:00 booking slot sat
  below a 16:00 meeting in the same cell. They are now merged chronologically,
  all-day entries first, in every view at once.

- **Moving an event's start date moves its end date with it.** The two dates
  were independent: pushing an event forward left its end where it was, so the
  event finished before it began and saving answered “Database error” without
  saying what was wrong. The end now follows the start and keeps the event the
  same length, and dragging the end before the start stops it on the first day
  instead. An evening that runs past midnight (22:00–01:00) is still a
  three-hour event, not a negative one.

- **A date range the server cannot accept is refused with a sentence, not a
  “Database error”.** The table has always refused an event that ends before it
  starts; reaching that constraint produced an opaque 500. The range is checked
  before the write now, and the form shows what is wrong.

- **An event you close without saving takes its video call with it.** The room
  behind a call has to be created while the event is still being written, and it
  used to stay behind when the event did not: abandoning the form, or removing
  the call from it, left the room in place for ever. The form now says which way
  it went - saved, or thrown away - and whoever hosts the call acts on it.

### Changed

- **One card for an event, whether it exists yet or not.** Clicking an event
  opened a detail window; creating one opened a small card. They showed the same
  event an inch apart and agreed on almost nothing - different surface,
  different rows, and the video call dressed by the meeting module in one and a
  bare button in the other. There is one card now: empty for a new event, filled
  for an existing one. Consulting and changing are the same gesture - the rows
  open already filled - and what only an existing event can offer came with it:
  invite with a link, send by e-mail, delete, duplicate, copy, labels, print,
  its reminders and its visibility, all editable rather than merely displayed.
  Changing or deleting one occurrence of a series asks which occurrences, in the
  same words for both.

- **The quick card offers the same video call as the full editor.** It created
  the room through a private path of its own, so the module that hosts meetings
  dressed the editor's row and not this one - and the link it wrote landed in
  the *location* field rather than in the event's link. Both forms now go
  through the same extension point, and a room created from the card is the same
  draft as one created from the editor: it survives “More options”, and it is
  taken back if the card is dismissed.

- **The quick-create card is the event form, not a look-alike.** It sat on white
  with outlined boxes while the full editor sat on a tint with filled fields -
  the same five fields, dressed two different ways, one click apart. The card
  now wears the same surface and the same fields as the editor it opens into.

- **The reminder row lines up with the rest of the form.** It drew its own icon
  gutter instead of using the shared one, which put its fields six pixels left
  of every other field in the column.

- **The event form has one vertical rhythm.** Its rows were 20 px apart, the
  date lines 4 px, and a reminder sat 6 px above the link that adds another -
  spacing that reads as though some fields belong together and others do not.
  Every gap is the same now, and the first field of each region starts on the
  same line.

- **An event's video call is a link of its own, typed or pasted like any
  other.** The video row used to be a single button that only worked when a
  module of this instance hosted meetings, and it stored the link in the
  event's place - so a call held anywhere else could not be attached, and a
  call and a place could not coexist. The row is now a link field, kept apart
  from the place; the event's detail offers to join it, opening a link into
  this instance in the app and any other in its own tab. Events saved before
  the link had a field of its own are read back into it.

- **Whoever hosts meetings on this instance may replace that field.** Calendar
  declares the place (`video-meeting-field`) and never names a module: if
  someone active has claimed it, their control stands where the field stood
  and their mark replaces the row's generic camera; otherwise the field and
  the camera do. The same bargain as the map behind a building's coordinates.

- **Emptying a text field on an event now clears it.** Saving an event with
  its place, description or link emptied kept the old value, because an absent
  field and a blank one were read the same way. A blank now means "clear".

- **"Find a time" is a calendar, not a list of proposals.** It used to ask for a
  date range and office hours and then print slots where everyone happened to be
  free. That answers a different question from the one an organiser is holding:
  they are looking at a week, they already know which morning would work, and
  they want to see what stands in the way of it. The tab now shows the
  calendars themselves - a day or a week, navigable, with the hours in your own
  zone and in the second zone when you keep one - with your events drawn on
  them, your guests' busy time as a band across the column, and the meeting as
  a block you click or drag onto the hour you want. Its duration is carried
  over unchanged; the hour is what this tab is for.

- **The event window's side margins are narrower**, giving the form back the
  width the margins were holding.

- **The guest and room lists no longer live inside the event's details tab.**
  They are a region of their own, beside it: they stay in view while you look
  for an hour - which is exactly when you want to see who you are trying to
  gather - and the details tabs no longer rule a column they do not command.
  The two regions start on the same line, each strip drawn over its own content,
  and the tabbed region is raised onto a white card.

- **The event form stands on a tint instead of on white**, and its fields -
  text, description, dates, guests, the calendar and status lists - are filled
  boxes with no outline at rest. A field is then something the eye picks out by
  its shape, and the blue stroke it grows on focus is the only line in the form
  that means anything.

- **The event editor is a window now.** It was a card that imitated one, with
  its own drag, its own top bar and its own close button - the one window in the
  product that behaved differently. It is the shared window: it can be moved and
  RESIZED, Escape closes it, and on a phone it fills the screen. The event is
  named at the top of the form it names, and **Save** sits at the bottom right
  where a window's action belongs; the band says which event is being written,
  so a window buried under others is still identifiable. A refused save is also
  stated at the top of the form instead of at the bottom, where it took a scroll
  to find.

- **The event title shows a three-pixel stroke when it has focus.** It drew a
  one-pixel line, thin enough to miss on a high-density screen, where every
  other field marks focus with three. The stroke is reserved at rest too, so the
  title does not move when you click into it.
- **The event editor is built from the shared controls.** Its tab strip was a
  hand-made imitation and three of its fields were bare markup; they are the
  product's own controls now, so they carry the same focus mark, the same
  keyboard behaviour and the same heights as everywhere else. The tab labels
  also line up with the title above them and the fields below them, instead of
  sitting on a third margin of their own.

### Added

- **Creating an event no longer opens a form.** Clicking a slot now draws a
  provisional block right where you clicked - named "(No title)" until you name
  it, and following the title and the hour as you change them - and opens a small
  card beside it carrying what an event needs to exist: a title, the day, guests,
  a video meeting, a place, a description and the calendar it goes to. Most
  events are a title and an hour; asking for a full sheet to get there put the
  save button at the far end of a form nobody wanted to cross. Everything else
  is one click away, behind **More options**, which hands the editor what has
  already been typed rather than starting again.
  Clicking a day in the month grid starts an event AT an hour - the same default
  the editor would have used - rather than a whole day: a whole-day block is
  drawn as a banner, and a banner reserves its height in every cell of the week,
  which pushed the other days' events down while never appearing among the
  events of the day it belonged to.
  **Escape** gives up on the event being composed: the card closes and the
  provisional block leaves the grid with it. **Shift+C** opens this card from
  anywhere, while **C** still goes straight to the full editor - two gestures,
  because an event you already know is complicated should not have to pass
  through a small card first.

### Changed

- **The calendar now wears the platform's blue.** It carried its own accent, the
  purple of its logo; every surface that took that colour - the day marker, the
  buttons, the default colour of a new event - is now the same blue as the rest
  of the product. Purple remains available as an event colour, it is simply no
  longer the one chosen for you.

- **Book a room while you are still writing the invitation.** The room list used
  to appear only once the meeting had been saved, so anyone creating an event
  simply never saw it. It is now beside the guest list from the first keystroke,
  and each room says whether it is free **at the hour currently in the form** -
  naming the meeting that holds it when it is not, because "unavailable" leaves
  the reader with nothing to do and "held by the weekly review" lets them go and
  ask. Several rooms can be picked, and a taken one can still be chosen: the
  meeting is not the room's to cancel, so the room answers and its refusal is
  read beside everyone else's.
  Guests and rooms are two lists of the same rank, so they sit in two tabs
  rather than one stacked under the other, and the rooms tab is simply absent
  on an instance that has declared no room. Each room is read as columns - its
  own name, then the building and floor, then how many it seats and what it is
  equipped with - instead of the single composed string that packs all four into
  a line nobody scans.
  The location field is left to the geographic address, deliberately: a room is
  a participant of the meeting, not the place it is written down as.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **Moving a meeting now asks its rooms again.** A room that had agreed to
  Tuesday at ten stayed marked as accepting after the meeting was moved to
  Wednesday at three - so two meetings could quietly own the same room. Every
  room held by a meeting is re-decided when its times change, and declines when
  it is no longer free.
- **Room usage figures are now cut into days and hours where you live.** The
  bookings were grouped by the clock in UTC, so a nine o'clock meeting in Paris
  was counted at eight, and an early one in Tokyo landed on the previous day.
  The caller now names the time zone and every day and hour is read on a clock
  there; the instants themselves never changed.

### Added

- **The module can now report what its rooms were used for.** It answers, over a
  period, how many bookings the rooms held and for how many hours, day by day and
  hour by hour, per room, and how many hours were handed back automatically.
  Recurring bookings are counted occurrence by occurrence: a weekly meeting
  occupies its room every week, and counting it once would show the busiest room
  in the building as idle.

- **Everyone on the meeting is told when its room goes back.** The organiser and
  the guests get the same notice they get for any other change to the event -
  because that is what happened. The meeting itself is untouched.

- **A room that nobody is coming to is given back.** When every invitee but one
  has declined, the room declines too and returns to the pool, so the next person
  looking for a space can have it - and your meeting is left alone, because two
  people who cannot come do not cancel it. The organiser sees the room marked as
  released rather than merely refused, which is a different thing from a room
  that turned the meeting down because it was already booked.
  Nothing is ever taken back at the last moment, or from a booking where the
  stakes are high: a meeting starting within half an hour keeps its room, and so
  does one that runs longer than four hours, one held in a room seating twenty or
  more, and one with a guest from outside the organisation, whose answer we
  cannot read. An administrator can also exempt a specific room, or a group whose
  meetings must always keep theirs.

- **A meeting room can now be invited to an event, and it answers.** Pick a room
  from the organisation's directory and it joins the guest list like anyone
  else: it accepts when it is free, and it declines when it is already taken -
  naming the meeting that holds it, so "held by the weekly review, 14:00" is
  what you read instead of "unavailable". A taken room never cancels your
  meeting; it simply says no, where you read everyone else's answer.
  Recurring meetings are checked occurrence by occurrence, which is the case
  that matters: a room is most often held by the weekly meeting rather than by a
  one-off.
### Added
- **Invitation e-mails carry Yes / No / Maybe buttons.** Each guest receives their own answer link, so someone outside the instance can reply from their mail client without an account. Answering records the response on the event straight away.
- **New administrator setting "Public URL of the instance"** (Calendar → Sharing). It is the address invitation answer links are built on; left empty, invitations simply carry no buttons and guests answer from their own calendar.

- **Meeting invitations are now e-mailed to your guests.** When you create an
  event with guests - and you can now add them right from the creation dialog,
  no longer only after saving - Kubuno asks the Mail module to send each guest a
  proper invitation carrying an iCalendar (`.ics`) attachment. Updating the
  meeting re-sends it, and cancelling (deleting) the meeting sends a
  cancellation. When a guest accepts, declines or answers "maybe" from their
  mail client, their response is reflected back on the event automatically.

- **You now see the meetings you were invited to in your own calendar**, even
  when the organizer never shared their calendar with you - an invitation is its
  own reason to show the event.

- **New administrator setting "Send invitations by e-mail" (on by default).**
  Turn it off and guests are still recorded on the event, but no mail leaves the
  instance.

### Changed

- **This module now installs as a Kubuno package (`.kbpkg`) only.** Its system
  packages (Debian/RPM and the Windows and macOS installers) are no longer
  built: the module is distributed as one `.kbpkg` per platform (Linux, Windows,
  macOS) that the Kubuno server installs itself - from the admin console, or
  offline with `kubuno modules:install <file>.kbpkg`.
- **Dates and times are now written by the platform in the reader's language.**
  Calendar's date and time formatting moved to the in-house Intl API in
  `@kubuno/sdk`, and the `date-fns` dependency is gone. Day, month and weekday
  names, week numbers and the 12 h/24 h clock now follow each reader's language
  and regional conventions instead of a fixed pattern.

- Internal: the translations file was split into one file per language under
  `frontend/src/i18n/` (was a single 4,600-line module), for maintainability. No
  user-facing change - the exact same strings are registered.

- **A guest is now linked to their Kubuno account** when their address matches
  one, and the organizer appears in the guest list as the meeting's host. The
  per-guest "send by e-mail" (`mailto:`) shortcut is gone, since the invitation
  is now sent for you.

### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **Stale RSVP replies no longer overwrite a fresher answer.** A reply that
  answers an out-of-date invitation (one superseded by a later change to the
  meeting) is ignored.

- Removed two internal event notifications (`EventUpdated`/`EventDeleted`) that
  were malformed and silently rejected on every event edit and deletion since
  the module shipped.


- **The README now opens with the module's logo.** The public README on
  GitHub now shows the module's designer logo (the same PNG shown as the
  browser tab icon and in the applications menu) at the top of the page - the
  repository landing now matches the icon a signed-in user sees inside the
  platform. The image ships in-repo, under `.github/logo.png`, so it renders
  even when the repo is browsed offline.

- **New Calendar logo** - a violet hexagon with a white calendar grid, used
  as the browser-tab icon and in the applications menu. It is now raster (PNG)
  designer artwork.

- **The advanced-search panel and the search bar now stay in sync both ways.**
  Opening the panel pre-fills the "Subject" field with the bar's current text,
  and editing that field rewrites the bar's text live (running the search as
  you type, exactly like typing in the bar). The calendar's search is plain
  free text matched against event titles and descriptions - the other panel
  fields (location, excluded words, dates, scope) are state filters with no
  text representation, so they intentionally stay panel-only. "Reset" now also
  clears the search bar's text.




### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).

- **A withdrawn dependency is no longer used.** A crate deep in the tree
  (`spin` 0.9.8, pulled in through the HTTP stack) was yanked by its authors.
  No vulnerability was announced, but a withdrawn crate has no business in a
  release; the lockfile now takes the version that replaced it.
- **The package could not be built where `zip` is absent.** The Windows job of
  the continuous integration has no `zip`, so the Windows package was simply lost
  the first time it was attempted - a script failure, not a build failure. The
  builder now falls back to 7-Zip, then to PowerShell.
### Added

- **`createEvent` accepts a `status`** (confirmed/tentative) so callers can
  reflect an invitation RSVP when adding the event.

- **`createEvent` inter-module service.** Other modules (mail's "Add to
  calendar" on a rich card, for one) can now create an event without knowing the
  user's calendars: the service resolves a writable default calendar and creates
  the event there.

- **This module now ships a `.kbpkg`** - the single package format a Kubuno
  server installs by itself, the same file on Linux, Windows and macOS. It
  carries the same binary, interface and manifest as the system packages,
  arranged the way the server expects to find a module on disk, plus a
  `SHA256SUMS` so a copy carried offline can be checked without the catalogue.
  Nothing changes for existing installations: the `.deb`, `.rpm`, `.exe` and
  `.pkg` are still published, and a catalogue that sees both simply prefers the
  new one. It is also the only format the server can unpack without an external
  tool, which is what makes one-click installation possible away from
  Debian-like systems.
### Fixed

- The Windows desktop app opened with `--sample` showed no events: the sample dataset was pinned to October 2026, so it is now shifted next to the date the app opens on (today, or `--date`).
- **A built package could be thrown away instead of published.** The job that
  attaches a package to the release waited ten minutes for another workflow to
  create that release, then gave up with "release never appeared - build.yml
  likely failed". The diagnosis was wrong: on a repository whose `.deb` takes
  longer than ten minutes to build, the release simply did not exist yet, and a
  package that had built perfectly was discarded. Four modules reached v0.1.6
  with packages missing for some systems because of it. The job now creates the
  release itself when it is missing, so it no longer depends on another workflow
  finishing first.
### Added

- **Security policy and CI quality gate.** A `SECURITY.md` documents how to
  report vulnerabilities, and a CI workflow enforces `clippy -D warnings`, a
  dependency-vulnerability audit (`cargo audit`) and the frontend typecheck/tests.

### Security

- **Calendar now authenticates proxied requests from a signed token instead of
  trusting plain headers.** Requests must carry a valid `X-Kubuno-Auth` token
  minted by the core with this module's internal secret (see `kubuno-modauth`),
  rather than reading `X-Kubuno-User-*` headers at face value - which any process
  reaching Calendar's loopback port could otherwise forge to act as any user.

## [0.1.6] - 2026-08-19

### Changed

- **Pill-shaped buttons are gone from the interface.** Filter chips, view
  segments, tab selectors and action buttons that were drawn as pills now use the
  same 4 px corner radius as every other button - the shape set them apart for no
  reason other than habit. Round buttons that hold a lone icon, avatars, status
  dots and non-clickable badges keep their shape: a circle around a single glyph
  is not a pill.

- Theme tokens: two colours for navigation labels (`--color-text-nav`,
  `--color-text-nav-active`). Every module carries the same token sheet, so the
  values must match across them - whichever bundle loads last would otherwise
  win. No visible change inside this module.

### Changed

- Default application background token aligned with the core (`--body-bg` `#f8fafd`). Only
  visible when the module runs standalone: inside the shell the active theme sets it.

[Unreleased]: https://github.com/kubuno/calendar/compare/v0.1.11...HEAD
[0.1.11]: https://github.com/kubuno/calendar/releases/tag/v0.1.11
[0.1.10]: https://github.com/kubuno/calendar/releases/tag/v0.1.10
[0.1.9]: https://github.com/kubuno/calendar/releases/tag/v0.1.9
[0.1.8]: https://github.com/kubuno/calendar/releases/tag/v0.1.8
[0.1.7]: https://github.com/kubuno/calendar/releases/tag/v0.1.7
[0.1.6]: https://github.com/kubuno/calendar/releases/tag/v0.1.6
