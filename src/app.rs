use std::time::{Duration, Instant};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::form::{Field, Form};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::theme::ThemeMode;
use gpui_kit::component::{ActiveTheme as _, IconName, Sizable as _, Theme, WindowExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, Render, SharedString, Styled as _, Task, Window,
    div, rems,
};

use crate::components::timer_ring::TimerRing;
use crate::services::persistence;
use crate::state::{
    PomodoroSettings, PomodoroState, ThemePreference, TickOutcome, TimerPhase, TimerStatus,
};

gpui_kit::actions!([
    ToggleTimer,
    ResetTimer,
    SkipTimer,
    OpenSettings,
    CloseSettings,
    ToggleTheme
]);

pub fn key_bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("space", ToggleTimer, Some("Pomodoro")),
        KeyBinding::new("r", ResetTimer, Some("Pomodoro")),
        KeyBinding::new("s", SkipTimer, Some("Pomodoro")),
        KeyBinding::new("t", ToggleTheme, Some("Pomodoro")),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("escape", CloseSettings, None),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppView {
    Timer,
    Settings,
}

pub struct PomodoroApp {
    state: PomodoroState,
    view: AppView,
    focus_input: Entity<InputState>,
    short_break_input: Entity<InputState>,
    long_break_input: Entity<InputState>,
    sessions_input: Entity<InputState>,
    draft_auto_start_breaks: bool,
    draft_auto_start_focus: bool,
    draft_notify_on_complete: bool,
    settings_error: Option<SharedString>,
    focus_handle: FocusHandle,
    _timer_task: Task<()>,
}

impl PomodoroApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_input = cx.new(|cx| InputState::new(window, cx).placeholder("25"));
        let short_break_input = cx.new(|cx| InputState::new(window, cx).placeholder("5"));
        let long_break_input = cx.new(|cx| InputState::new(window, cx).placeholder("15"));
        let sessions_input = cx.new(|cx| InputState::new(window, cx).placeholder("4"));

        let focus_handle = cx.focus_handle().tab_stop(true);
        window.focus(&focus_handle, cx);

        let background = cx.background_executor().clone();

        // Load persisted state off the UI thread, then apply it on the main context.
        let load_task = cx.spawn_in(window, async move |this, cx| {
            let loaded = background
                .spawn(async { persistence::load_persisted() })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.state.status == TimerStatus::Idle {
                    this.state = PomodoroState::from_persisted(loaded);
                    this.apply_theme_from_settings(window, cx);
                    this.sync_inputs_with_settings(window, cx);
                    cx.notify();
                }
            });
        });
        // Fire-and-forget: the weak entity ensures the task ends if the view drops.
        load_task.detach();

        // Lightweight 100ms UI ticker; countdown uses wall-clock deadlines to avoid drift.
        let timer_background = cx.background_executor().clone();
        let timer_task = cx.spawn_in(window, async move |this, cx| {
            loop {
                timer_background.timer(Duration::from_millis(100)).await;
                let result = this.update_in(cx, |this, window, cx| {
                    let outcome = this.state.sync_deadline(Instant::now());
                    let was_running = this.state.status.is_running();
                    if outcome.completed() {
                        this.handle_phase_completed(outcome, window, cx);
                        this.persist_async(cx);
                        cx.notify();
                    } else if was_running {
                        cx.notify();
                    }
                });
                if result.is_err() {
                    break;
                }
            }
        });

        let defaults = PomodoroSettings::default();
        Self {
            state: PomodoroState::new(defaults.clone()),
            view: AppView::Timer,
            focus_input,
            short_break_input,
            long_break_input,
            sessions_input,
            draft_auto_start_breaks: defaults.auto_start_breaks,
            draft_auto_start_focus: defaults.auto_start_focus,
            draft_notify_on_complete: defaults.notify_on_complete,
            settings_error: None,
            focus_handle,
            _timer_task: timer_task,
        }
    }

    fn apply_theme_from_settings(&self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = match self.state.settings.theme {
            ThemePreference::Light => ThemeMode::Light,
            ThemePreference::Dark => ThemeMode::Dark,
        };
        Theme::change(mode, Some(window), cx);
    }

    fn sync_inputs_with_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.state.settings.clone();
        self.focus_input.update(cx, |input, cx| {
            input.set_value(settings.focus_minutes.to_string(), window, cx);
        });
        self.short_break_input.update(cx, |input, cx| {
            input.set_value(settings.short_break_minutes.to_string(), window, cx);
        });
        self.long_break_input.update(cx, |input, cx| {
            input.set_value(settings.long_break_minutes.to_string(), window, cx);
        });
        self.sessions_input.update(cx, |input, cx| {
            input.set_value(settings.sessions_before_long_break.to_string(), window, cx);
        });
        self.draft_auto_start_breaks = settings.auto_start_breaks;
        self.draft_auto_start_focus = settings.auto_start_focus;
        self.draft_notify_on_complete = settings.notify_on_complete;
        self.settings_error = None;
    }

    fn persist_async(&self, cx: &mut Context<Self>) {
        let data = self.state.to_persisted();
        cx.background_executor()
            .spawn(async move {
                if let Err(error) = persistence::save_persisted(&data) {
                    tracing::warn!(%error, "failed to persist pomodoro state");
                }
            })
            .detach();
    }

    fn toggle_timer(&mut self, cx: &mut Context<Self>) {
        self.state.toggle(Instant::now());
        cx.notify();
    }

    fn reset_timer(&mut self, cx: &mut Context<Self>) {
        self.state.reset();
        cx.notify();
    }

    fn skip_timer(&mut self, cx: &mut Context<Self>) {
        self.state.skip();
        self.persist_async(cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.state.settings.theme.toggled();
        self.state.settings.theme = next;
        self.apply_theme_from_settings(window, cx);
        self.persist_async(cx);
        cx.notify();
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view = AppView::Settings;
        self.sync_inputs_with_settings(window, cx);
        cx.notify();
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Settings {
            self.view = AppView::Timer;
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn save_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let parse_field = |value: String, label: &str| -> Result<u32, SharedString> {
            value
                .trim()
                .parse::<u32>()
                .map_err(|_| SharedString::from(format!("「{label}」必須是正整數")))
        };

        let focus = parse_field(self.focus_input.read(cx).value().to_string(), "專注時長");
        let short_break = parse_field(
            self.short_break_input.read(cx).value().to_string(),
            "短休息時長",
        );
        let long_break = parse_field(
            self.long_break_input.read(cx).value().to_string(),
            "長休息時長",
        );
        let sessions = parse_field(
            self.sessions_input.read(cx).value().to_string(),
            "長休息間隔",
        );

        let (focus, short_break, long_break, sessions) =
            match (focus, short_break, long_break, sessions) {
                (Ok(a), Ok(b), Ok(c), Ok(d)) => (a, b, c, d),
                (Err(e), _, _, _) | (_, Err(e), _, _) | (_, _, Err(e), _) | (_, _, _, Err(e)) => {
                    self.settings_error = Some(e);
                    cx.notify();
                    return;
                }
            };

        let new_settings = PomodoroSettings {
            focus_minutes: focus,
            short_break_minutes: short_break,
            long_break_minutes: long_break,
            sessions_before_long_break: sessions,
            auto_start_breaks: self.draft_auto_start_breaks,
            auto_start_focus: self.draft_auto_start_focus,
            notify_on_complete: self.draft_notify_on_complete,
            ..self.state.settings.clone()
        };
        self.state.apply_settings(new_settings);
        self.sync_inputs_with_settings(window, cx);
        self.view = AppView::Timer;
        window.focus(&self.focus_handle, cx);
        self.persist_async(cx);

        window.push_notification(
            Notification::success("計時設定已更新").title("設定已儲存"),
            cx,
        );
        cx.notify();
    }

    fn handle_phase_completed(
        &mut self,
        outcome: TickOutcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(completed) = outcome.phase_completed
            && self.state.settings.notify_on_complete
        {
            let (title, message) = match completed {
                TimerPhase::Focus => (
                    "專注完成",
                    format!(
                        "已完成第 {} 顆蕃茄，接下來是{}。",
                        self.state.completed_focus_sessions,
                        outcome.next_phase.map(TimerPhase::label).unwrap_or("休息")
                    ),
                ),
                TimerPhase::ShortBreak => ("短休息結束", "準備開始下一輪專注。".to_string()),
                TimerPhase::LongBreak => ("長休息結束", "準備開始全新一輪蕃茄。".to_string()),
            };
            window.push_notification(Notification::success(message).title(title), cx);
        }
    }

    fn on_toggle_timer(&mut self, _: &ToggleTimer, _: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Timer {
            self.toggle_timer(cx);
        }
    }

    fn on_reset_timer(&mut self, _: &ResetTimer, _: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Timer {
            self.reset_timer(cx);
        }
    }

    fn on_skip_timer(&mut self, _: &SkipTimer, _: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Timer {
            self.skip_timer(cx);
        }
    }

    fn on_open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Timer {
            self.open_settings(window, cx);
        } else {
            self.close_settings(window, cx);
        }
    }

    fn on_close_settings(
        &mut self,
        _: &CloseSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_settings(window, cx);
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, window: &mut Window, cx: &mut Context<Self>) {
        if self.view == AppView::Timer {
            self.toggle_theme(window, cx);
        }
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = self.state.settings.theme == ThemePreference::Dark;
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().foreground)
                            .child("蕃茄時鐘"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Rust · GPUI · GPUI Kit 1.0"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new("toggle-theme")
                            .ghost()
                            .small()
                            .icon(if is_dark {
                                IconName::Sun
                            } else {
                                IconName::Moon
                            })
                            .tooltip(format!(
                                "切換為{}主題 (T)",
                                self.state.settings.theme.toggled().label()
                            ))
                            .accessibility_label("切換主題")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_theme(window, cx);
                            })),
                    )
                    .child(
                        Button::new("open-settings")
                            .ghost()
                            .small()
                            .icon(IconName::Settings)
                            .tooltip("開啟設定")
                            .accessibility_label("設定")
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.view == AppView::Timer {
                                    this.open_settings(window, cx);
                                } else {
                                    this.close_settings(window, cx);
                                }
                            })),
                    ),
            )
    }

    fn render_phase_selector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_2()
            .child(div().flex().flex_row().items_center().gap_1().children(
                TimerPhase::ALL.into_iter().enumerate().map(|(ix, phase)| {
                    let button = Button::new(("phase-tab", ix))
                        .small()
                        .label(phase.label())
                        .tooltip(match phase {
                            TimerPhase::Focus => {
                                format!("{} 分鐘專注", self.state.settings.focus_minutes)
                            }
                            TimerPhase::ShortBreak => {
                                format!("{} 分鐘短休息", self.state.settings.short_break_minutes)
                            }
                            TimerPhase::LongBreak => {
                                format!("{} 分鐘長休息", self.state.settings.long_break_minutes)
                            }
                        });
                    let button = if self.state.phase == phase {
                        button.primary()
                    } else {
                        button.ghost()
                    };
                    button.on_click(cx.listener(move |this, _, _, cx| {
                        if this.state.phase != phase || this.state.status != TimerStatus::Idle {
                            this.state.set_phase(phase);
                            cx.notify();
                        }
                    }))
                }),
            ))
    }

    fn render_cycle_dots(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let total = self.state.settings.sessions_before_long_break.max(1);
        let completed = self.state.cycle_progress();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_1p5()
            .children((0..total).map(move |index| {
                let filled = index < completed;
                div()
                    .w(rems(0.5))
                    .h(rems(0.5))
                    .rounded_full()
                    .bg(if filled {
                        cx.theme().primary
                    } else {
                        cx.theme().border
                    })
            }))
    }

    fn render_timer_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_running = self.state.status == TimerStatus::Running;
        let primary_label = match self.state.status {
            TimerStatus::Running => "暫停",
            TimerStatus::Paused => "繼續",
            TimerStatus::Idle => "開始",
        };
        let primary_icon = if is_running {
            IconName::Pause
        } else {
            IconName::Play
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .gap_5()
            .w_full()
            .child(self.render_phase_selector(cx))
            .child(TimerRing::new(
                self.state.phase,
                self.state.formatted_time(),
                self.state.status.label(),
                self.state.remaining_percent(),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.state.phase.subtitle()),
                    )
                    .child(self.render_cycle_dots(cx))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(cx.theme().muted_foreground)
                            .child(format!(
                                "已完成 {} 顆蕃茄",
                                self.state.completed_focus_sessions
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .w_full()
                    .child(
                        Button::new("toggle-timer")
                            .primary()
                            .icon(primary_icon)
                            .label(primary_label)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_timer(cx);
                            })),
                    )
                    .child(
                        Button::new("reset-timer")
                            .outline()
                            .icon(IconName::RefreshCw)
                            .label("重置")
                            .tooltip("重置目前計時 (R)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reset_timer(cx);
                            })),
                    )
                    .child(
                        Button::new("skip-timer")
                            .outline()
                            .icon(IconName::ArrowRight)
                            .label("跳過")
                            .tooltip("跳到下一階段 (S)")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.skip_timer(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child("Space 開始/暫停 · R 重置 · S 跳過 · T 切換主題"),
            )
    }

    fn render_settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .child("計時設定"),
                    )
                    .child(
                        Button::new("back-to-timer")
                            .ghost()
                            .small()
                            .label("返回計時")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_settings(window, cx);
                            })),
                    ),
            )
            .child(
                Form::new()
                    .child(
                        Field::new()
                            .label("專注時長（1–180 分鐘）")
                            .child(Input::new(&self.focus_input)),
                    )
                    .child(
                        Field::new()
                            .label("短休息時長（1–60 分鐘）")
                            .child(Input::new(&self.short_break_input)),
                    )
                    .child(
                        Field::new()
                            .label("長休息時長（1–120 分鐘）")
                            .child(Input::new(&self.long_break_input)),
                    )
                    .child(
                        Field::new()
                            .label("幾顆蕃茄後長休息（1–12）")
                            .child(Input::new(&self.sessions_input)),
                    )
                    .child(
                        Field::new().label_indent(false).child(
                            Switch::new("auto-start-breaks")
                                .label("專注結束後自動開始休息")
                                .checked(self.draft_auto_start_breaks)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.draft_auto_start_breaks = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        Field::new().label_indent(false).child(
                            Switch::new("auto-start-focus")
                                .label("休息結束後自動開始下一輪專注")
                                .checked(self.draft_auto_start_focus)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.draft_auto_start_focus = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        Field::new().label_indent(false).child(
                            Switch::new("notify-on-complete")
                                .label("階段完成時顯示桌面通知")
                                .checked(self.draft_notify_on_complete)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.draft_notify_on_complete = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                    .footer(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new("cancel-settings")
                                    .ghost()
                                    .label("取消")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.close_settings(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("save-settings")
                                    .primary()
                                    .label("儲存設定")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_settings(window, cx);
                                    })),
                            ),
                    ),
            )
            .when_some(self.settings_error.clone(), |this, error| {
                this.child(div().text_sm().text_color(cx.theme().danger).child(error))
            })
    }
}

impl Render for PomodoroApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("pomodoro-root")
            .track_focus(&self.focus_handle)
            .key_context("Pomodoro")
            .on_action(cx.listener(Self::on_toggle_timer))
            .on_action(cx.listener(Self::on_reset_timer))
            .on_action(cx.listener(Self::on_skip_timer))
            .on_action(cx.listener(Self::on_open_settings))
            .on_action(cx.listener(Self::on_close_settings))
            .on_action(cx.listener(Self::on_toggle_theme))
            .flex()
            .flex_col()
            .size_full()
            .p_6()
            .gap_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.render_header(cx))
            .child(match self.view {
                AppView::Timer => self.render_timer_view(cx).into_any_element(),
                AppView::Settings => self.render_settings_view(cx).into_any_element(),
            })
    }
}
