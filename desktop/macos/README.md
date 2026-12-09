# Kubuno Calendar for macOS

`kubuno-calendar-desktop-macos` (binary `kubuno-calendar-desktop`): the app of
[`../common`](../common/kubuno-calendar-desktop-common) with the portable platform, and its text interface
(`app::TextUi`: the month grid and an agenda of the coming days) until the Kubuno desktop framework renders on macOS.
macOS overrides nothing yet: its native window and services will join this folder as implementations of the extension
points of `kubuno_calendar_desktop_common::platform`.

```sh
cargo run -p kubuno-calendar-desktop-macos -- --sample                       # from desktop/
cargo run -p kubuno-calendar-desktop-macos -- --sample --date 2026-10-14 --days 7 --culture en
cargo run -p kubuno-calendar-desktop-macos -- --doc <calendar-id>            # a calendar of the account's server
```

Without `--doc` the app shows an offline sample dataset and says so. With `--doc` it reads the calendar through the
token broker of the Kubuno desktop shell (which must be running and signed in); it never holds a password.
