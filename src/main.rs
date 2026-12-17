mod app;
mod components;
mod services;
mod state;

use gpui_kit::component::Theme;
use gpui_kit::component::theme::ThemeMode;
use gpui_kit::{
    AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use tracing_subscriber::EnvFilter;

use crate::app::PomodoroApp;

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("pomodoro_gpui=info,warn"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

fn main() {
    init_tracing();

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            cx.bind_keys(app::key_bindings());

            // Initial desktop window geometry is a platform boundary (440 x 720 logical px).
            let bounds = Bounds::centered(None, size(px(440.0), px(720.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("蕃茄時鐘".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                window.set_window_title("蕃茄時鐘");
                cx.new(|cx| PomodoroApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
