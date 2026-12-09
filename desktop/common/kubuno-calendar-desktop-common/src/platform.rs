//! The platform extension points of Kubuno Calendar.
//!
//! Everything the app does is written once, in `desktop/common`; what only an operating system can do goes
//! through the traits below, each with a portable default, so the app builds and runs on any system with
//! nothing registered. An OS folder overrides only what it does better, in the [`Platform`] its entry point
//! hands to [`crate::app::run`].
//!
//! | Extension point | Portable default | Windows override (`desktop/windows`) |
//! |---|---|---|
//! | [`LaunchRules`] | `--sample` asks for the offline sample | also a Debug build under a debugger without `--live` |
//! | [`Clock`] | UTC from the system time (no zone database in the portable crates) | the local date, time and zone offset (Linux and macOS: `UnixLocalClock`, `localtime_r`) |
//! | [`UiHost`] | the month as text ([`crate::app::TextUi`]) | the calendar window (`desktop/common/kubuno-calendar-desktop-ui`, the framework host; with a splash screen on Windows) |

use std::sync::OnceLock;

use kubuno_calendar_core::date::Date;

/// How the command line is read where a system adds its own rules.
pub trait LaunchRules: Send + Sync {
    /// Whether the app shows the offline sample instead of the account's data. `args` includes the program name.
    fn sample_requested(&self, args: &[String]) -> bool {
        args.iter().skip(1).any(|a| a == "--sample")
    }
}

/// The local calendar date (the web's `new Date()`: « today », the today marker) and the viewer's zone offset
/// east of UTC in minutes (the web reads instants in the browser's local zone; the core takes this offset).
pub trait Clock: Send + Sync {
    fn today(&self) -> Date {
        // Portable default: UTC (no zone database in the sans-IO crates).
        Date::from_days(now_ms().div_euclid(86_400_000))
    }

    fn now_ms(&self) -> i64 {
        now_ms()
    }

    /// Minutes east of UTC of the viewer's local zone. The portable default is UTC (0).
    fn utc_offset_minutes(&self) -> i32 {
        0
    }
}

/// The system time in Unix milliseconds.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// The user interface: runs the app for these options until it closes, and returns the exit code.
pub trait UiHost {
    fn run(&self, options: &crate::app::Options) -> i32;
}

/// The portable defaults of every extension point.
#[derive(Debug, Default, Clone, Copy)]
pub struct Portable;

impl LaunchRules for Portable {}
impl Clock for Portable {}

/// The local clock on Unix systems (Linux, macOS): the local date and the zone offset from `localtime_r`, the
/// counterpart of the Windows `GetLocalTime` override. Falls back to UTC if the C library cannot convert.
#[cfg(unix)]
#[derive(Debug, Default, Clone, Copy)]
pub struct UnixLocalClock;

#[cfg(unix)]
impl UnixLocalClock {
    /// The broken-down local time of now: (date, minutes east of UTC).
    fn local(&self) -> Option<(Date, i32)> {
        let secs: libc::time_t = now_ms().div_euclid(1_000) as libc::time_t;
        // SAFETY: `localtime_r` writes only into the zeroed `tm` we own and reads `secs` by reference; it is
        // the re-entrant variant, safe to call from any thread.
        let tm = unsafe {
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&secs, &mut tm).is_null() {
                return None;
            }
            tm
        };
        let date = Date::new(tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32)?;
        Some((date, (tm.tm_gmtoff / 60) as i32))
    }
}

#[cfg(unix)]
impl Clock for UnixLocalClock {
    fn today(&self) -> Date {
        self.local().map(|(d, _)| d).unwrap_or_else(|| Portable.today())
    }

    fn utc_offset_minutes(&self) -> i32 {
        self.local().map(|(_, o)| o).unwrap_or(0)
    }
}


/// The extension points an entry point registers: the portable defaults, with what its OS overrides.
pub struct Platform {
    /// The system's name, for the logs (`windows`, `linux`, `macos`, `portable`).
    pub name: &'static str,
    pub launch: Box<dyn LaunchRules>,
    pub clock: Box<dyn Clock>,
}

impl Platform {
    /// Every extension point at its portable default.
    pub fn portable() -> Platform {
        Platform { name: "portable", launch: Box::new(Portable), clock: Box::new(Portable) }
    }
}

impl Platform {
    /// The portable defaults with the OS local clock: what the Linux and macOS entry points register.
    #[cfg(unix)]
    pub fn unix(name: &'static str) -> Platform {
        Platform { name, launch: Box::new(Portable), clock: Box::new(UnixLocalClock) }
    }
}

impl Default for Platform {
    fn default() -> Self {
        Platform::portable()
    }
}

static CURRENT: OnceLock<Platform> = OnceLock::new();

/// Registers the platform of this process (once; a second call is ignored and returns `false`).
pub fn install(platform: Platform) -> bool {
    CURRENT.set(platform).is_ok()
}

/// The registered platform, or the portable defaults when none was.
pub fn current() -> &'static Platform {
    CURRENT.get_or_init(Platform::portable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_rules_and_clock() {
        let args: Vec<String> = ["kubuno-calendar", "--sample"].iter().map(|s| s.to_string()).collect();
        assert!(Portable.sample_requested(&args));
        assert!(Portable.today().year >= 2024);
        assert_eq!(Portable.utc_offset_minutes(), 0);
    }
}
