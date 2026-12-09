mod app;
pub mod backend;
mod config;
mod geocoding;
mod i18n;
mod nws;
mod types;
mod views;

fn main() -> cosmic::iced::Result {
    init_logging();
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();
    i18n::init(&requested_languages);
    cosmic::applet::run::<app::AppModel>(())
}

/// Logs go to the journal under this binary's name, and to stdout for
/// `cargo run`. `RUST_LOG` overrides the default filter
fn init_logging() {
    use std::io::IsTerminal;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    use tracing_subscriber::{fmt, EnvFilter};

    let default_directive = if cfg!(debug_assertions) {
        "error,cosmic_ext_whether=debug,weathervane=debug"
    } else {
        "error,cosmic_ext_whether=warn,weathervane=info"
    };

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_directive));

    let fmt_layer = fmt::layer()
        .with_target(false)
        .with_ansi(std::io::stdout().is_terminal());

    // No journal socket (a container, a test harness): log to stdout only
    let journald_layer = tracing_journald::layer().ok();

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .with(journald_layer)
        .init();
}
