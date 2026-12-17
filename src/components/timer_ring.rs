use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window, div, rems,
};

use crate::state::TimerPhase;

/// Circular countdown dial rendered with GPUI Kit's `ProgressCircle`.
#[derive(IntoElement)]
pub struct TimerRing {
    phase: TimerPhase,
    time_text: SharedString,
    status_text: SharedString,
    remaining_percent: f32,
}

impl TimerRing {
    pub fn new(
        phase: TimerPhase,
        time_text: impl Into<SharedString>,
        status_text: impl Into<SharedString>,
        remaining_percent: f32,
    ) -> Self {
        Self {
            phase,
            time_text: time_text.into(),
            status_text: status_text.into(),
            remaining_percent,
        }
    }
}

impl RenderOnce for TimerRing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = match self.phase {
            TimerPhase::Focus => cx.theme().primary,
            TimerPhase::ShortBreak => cx.theme().success,
            TimerPhase::LongBreak => cx.theme().info,
        };

        ProgressCircle::new("pomodoro-timer-ring")
            .value(self.remaining_percent)
            .color(accent)
            .w(rems(16.5))
            .h(rems(16.5))
            .accessibility_label(format!("{} {}", self.phase.label(), self.time_text))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().muted_foreground)
                            .child(self.phase.label()),
                    )
                    .child(
                        div()
                            .text_size(rems(3.4))
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().foreground)
                            .child(self.time_text),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.status_text),
                    ),
            )
    }
}
