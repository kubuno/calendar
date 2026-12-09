# Kubuno Calendar for Linux

`kubuno-calendar-desktop-linux` (binary `kubuno-calendar-desktop`): the app of
[`../common`](../common/kubuno-calendar-desktop-common) with the local clock, opening the real calendar window
([`kubuno-calendar-desktop-ui`](../common/kubuno-calendar-desktop-ui), the same views and controls as on Windows) on the
Kubuno desktop framework's portable host: its own title bar, the CPU renderer and the X11 or Wayland backend.
`--text` runs the text interface instead (`app::TextUi`: the month grid and an agenda of the coming days); it is also what
the app shows when no display server is reachable. The splash screen is Windows-only and skipped here.

Not available yet (they arrive with the framework's platform services): reminder notifications (logged only) and the
system file dialogs of the iCalendar import and export.

```sh
cargo run -p kubuno-calendar-desktop-linux -- --sample                       # the window, from desktop/
cargo run -p kubuno-calendar-desktop-linux -- --sample --text                # the text interface
cargo run -p kubuno-calendar-desktop-linux -- --sample --date 2026-10-14 --days 7 --culture en
cargo run -p kubuno-calendar-desktop-linux -- --doc <calendar-id>            # a calendar of the account's server
```

Without `--doc` the app shows an offline sample dataset and says so. With `--doc` it reads the calendar through the
token broker of the Kubuno desktop shell (which must be running and signed in); it never holds a password.
