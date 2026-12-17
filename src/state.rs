use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// The three phases of the Pomodoro technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerPhase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl TimerPhase {
    pub const ALL: [TimerPhase; 3] = [
        TimerPhase::Focus,
        TimerPhase::ShortBreak,
        TimerPhase::LongBreak,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Focus => "專注",
            Self::ShortBreak => "短休息",
            Self::LongBreak => "長休息",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Focus => "保持專注，完成這一輪蕃茄",
            Self::ShortBreak => "起身活動、喝口水放鬆一下",
            Self::LongBreak => "已完成一輪蕃茄，好好休息一下",
        }
    }

    pub fn is_break(self) -> bool {
        !matches!(self, Self::Focus)
    }
}

/// Runtime execution state of the countdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
}

impl TimerStatus {
    pub fn is_running(self) -> bool {
        matches!(self, Self::Running)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "準備開始",
            Self::Running => "計時中",
            Self::Paused => "已暫停",
        }
    }
}

/// Persistent theme preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    Light,
    Dark,
}

impl ThemePreference {
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "淺色",
            Self::Dark => "深色",
        }
    }
}

/// User-configurable Pomodoro settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PomodoroSettings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub sessions_before_long_break: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
    pub notify_on_complete: bool,
    pub theme: ThemePreference,
}

impl Default for PomodoroSettings {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            sessions_before_long_break: 4,
            auto_start_breaks: false,
            auto_start_focus: false,
            notify_on_complete: true,
            theme: ThemePreference::Dark,
        }
    }
}

impl PomodoroSettings {
    pub const FOCUS_RANGE: (u32, u32) = (1, 180);
    pub const SHORT_BREAK_RANGE: (u32, u32) = (1, 60);
    pub const LONG_BREAK_RANGE: (u32, u32) = (1, 120);
    pub const SESSIONS_RANGE: (u32, u32) = (1, 12);

    pub fn clamped(mut self) -> Self {
        self.focus_minutes = self
            .focus_minutes
            .clamp(Self::FOCUS_RANGE.0, Self::FOCUS_RANGE.1);
        self.short_break_minutes = self
            .short_break_minutes
            .clamp(Self::SHORT_BREAK_RANGE.0, Self::SHORT_BREAK_RANGE.1);
        self.long_break_minutes = self
            .long_break_minutes
            .clamp(Self::LONG_BREAK_RANGE.0, Self::LONG_BREAK_RANGE.1);
        self.sessions_before_long_break = self
            .sessions_before_long_break
            .clamp(Self::SESSIONS_RANGE.0, Self::SESSIONS_RANGE.1);
        self
    }

    pub fn duration_for(&self, phase: TimerPhase) -> Duration {
        let minutes = match phase {
            TimerPhase::Focus => self.focus_minutes,
            TimerPhase::ShortBreak => self.short_break_minutes,
            TimerPhase::LongBreak => self.long_break_minutes,
        };
        Duration::from_secs(u64::from(minutes.max(1)) * 60)
    }
}

/// Data persisted between app launches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedData {
    pub settings: PomodoroSettings,
    pub completed_focus_sessions: u32,
    /// Number of completed focus sessions in the current cycle (0..sessions_before_long_break).
    pub cycle_position: u32,
}

/// Result of advancing the state machine by an elapsed duration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TickOutcome {
    pub phase_completed: Option<TimerPhase>,
    pub next_phase: Option<TimerPhase>,
    pub auto_started: bool,
}

impl TickOutcome {
    pub fn completed(&self) -> bool {
        self.phase_completed.is_some()
    }
}

/// Pure Pomodoro state machine; independent of GPUI for unit testing.
#[derive(Clone, Debug)]
pub struct PomodoroState {
    pub settings: PomodoroSettings,
    pub phase: TimerPhase,
    pub status: TimerStatus,
    pub remaining_ms: u64,
    pub total_ms: u64,
    pub completed_focus_sessions: u32,
    pub cycle_position: u32,
    /// Wall-clock deadline used while running to avoid timer drift.
    pub running_deadline: Option<Instant>,
}

impl PomodoroState {
    pub fn new(settings: PomodoroSettings) -> Self {
        let settings = settings.clamped();
        let total_ms = duration_millis(settings.duration_for(TimerPhase::Focus));
        Self {
            settings,
            phase: TimerPhase::Focus,
            status: TimerStatus::Idle,
            remaining_ms: total_ms,
            total_ms,
            completed_focus_sessions: 0,
            cycle_position: 0,
            running_deadline: None,
        }
    }

    pub fn from_persisted(data: PersistedData) -> Self {
        let settings = data.settings.clamped();
        let total_ms = duration_millis(settings.duration_for(TimerPhase::Focus));
        let cycle_position = data
            .cycle_position
            .min(settings.sessions_before_long_break.saturating_sub(1));
        Self {
            settings,
            phase: TimerPhase::Focus,
            status: TimerStatus::Idle,
            remaining_ms: total_ms,
            total_ms,
            completed_focus_sessions: data.completed_focus_sessions,
            cycle_position,
            running_deadline: None,
        }
    }

    pub fn to_persisted(&self) -> PersistedData {
        PersistedData {
            settings: self.settings.clone(),
            completed_focus_sessions: self.completed_focus_sessions,
            cycle_position: self.cycle_position,
        }
    }

    /// Start or resume the countdown from `now`.
    pub fn start(&mut self, now: Instant) {
        if self.status != TimerStatus::Running {
            self.status = TimerStatus::Running;
            let remaining_ms = self.remaining_ms.max(1);
            self.running_deadline = Some(now + Duration::from_millis(remaining_ms));
        }
    }

    /// Pause the countdown and freeze the remaining duration.
    pub fn pause(&mut self, now: Instant) {
        if self.status == TimerStatus::Running {
            if let Some(deadline) = self.running_deadline.take() {
                self.remaining_ms = deadline.saturating_duration_since(now).as_millis() as u64;
            }
            self.status = TimerStatus::Paused;
        }
    }

    /// Toggle between running and paused/idle.
    pub fn toggle(&mut self, now: Instant) {
        match self.status {
            TimerStatus::Running => self.pause(now),
            TimerStatus::Idle | TimerStatus::Paused => self.start(now),
        }
    }

    /// Reset current phase to its full duration and stop the timer.
    pub fn reset(&mut self) {
        self.status = TimerStatus::Idle;
        self.running_deadline = None;
        self.total_ms = duration_millis(self.settings.duration_for(self.phase));
        self.remaining_ms = self.total_ms;
    }

    /// Advance the state machine based on wall clock time.
    pub fn sync_deadline(&mut self, now: Instant) -> TickOutcome {
        if self.status != TimerStatus::Running {
            return TickOutcome::default();
        }
        let Some(deadline) = self.running_deadline else {
            return TickOutcome::default();
        };

        if now >= deadline {
            self.remaining_ms = 0;
            self.complete_current_phase()
        } else {
            self.remaining_ms = deadline.saturating_duration_since(now).as_millis() as u64;
            TickOutcome::default()
        }
    }

    /// Advance remaining time by an explicit elapsed amount (deterministic; used in tests).
    #[cfg(test)]
    pub fn tick(&mut self, elapsed: Duration) -> TickOutcome {
        if self.status != TimerStatus::Running {
            return TickOutcome::default();
        }
        let elapsed_ms = elapsed.as_millis() as u64;
        if elapsed_ms >= self.remaining_ms {
            self.remaining_ms = 0;
            self.complete_current_phase()
        } else {
            self.remaining_ms -= elapsed_ms;
            TickOutcome::default()
        }
    }

    fn complete_current_phase(&mut self) -> TickOutcome {
        let completed = self.phase;
        let now = Instant::now();
        let next_phase = match completed {
            TimerPhase::Focus => {
                self.completed_focus_sessions = self.completed_focus_sessions.saturating_add(1);
                self.cycle_position = self.cycle_position.saturating_add(1);
                if self.cycle_position >= self.settings.sessions_before_long_break {
                    TimerPhase::LongBreak
                } else {
                    TimerPhase::ShortBreak
                }
            }
            TimerPhase::ShortBreak => TimerPhase::Focus,
            TimerPhase::LongBreak => {
                self.cycle_position = 0;
                TimerPhase::Focus
            }
        };

        self.phase = next_phase;
        self.total_ms = duration_millis(self.settings.duration_for(next_phase));
        self.remaining_ms = self.total_ms;

        let should_auto_start = if next_phase.is_break() {
            self.settings.auto_start_breaks
        } else {
            self.settings.auto_start_focus
        };

        if should_auto_start {
            self.status = TimerStatus::Running;
            let remaining_ms = self.remaining_ms.max(1);
            self.running_deadline = Some(now + Duration::from_millis(remaining_ms));
        } else {
            self.status = TimerStatus::Idle;
            self.running_deadline = None;
        }

        TickOutcome {
            phase_completed: Some(completed),
            next_phase: Some(next_phase),
            auto_started: should_auto_start,
        }
    }

    /// Skip the current phase without crediting a completed focus session.
    pub fn skip(&mut self) -> TimerPhase {
        let next_phase = match self.phase {
            TimerPhase::Focus => {
                if self.cycle_position.saturating_add(1) >= self.settings.sessions_before_long_break
                    && self.cycle_position > 0
                {
                    TimerPhase::LongBreak
                } else {
                    TimerPhase::ShortBreak
                }
            }
            TimerPhase::ShortBreak => TimerPhase::Focus,
            TimerPhase::LongBreak => {
                self.cycle_position = 0;
                TimerPhase::Focus
            }
        };
        self.set_phase(next_phase);
        next_phase
    }

    /// Switch directly to a phase (e.g. clicking a mode button).
    pub fn set_phase(&mut self, phase: TimerPhase) {
        self.phase = phase;
        self.status = TimerStatus::Idle;
        self.running_deadline = None;
        self.total_ms = duration_millis(self.settings.duration_for(phase));
        self.remaining_ms = self.total_ms;
    }

    /// Apply updated settings and reset the current phase timer.
    pub fn apply_settings(&mut self, settings: PomodoroSettings) {
        self.settings = settings.clamped();
        self.cycle_position = self
            .cycle_position
            .min(self.settings.sessions_before_long_break.saturating_sub(1));
        self.reset();
    }

    /// Remaining fraction in 0.0..=100.0 for progress displays (starts full and drains to 0).
    pub fn remaining_percent(&self) -> f32 {
        if self.total_ms == 0 {
            return 0.0;
        }
        ((self.remaining_ms as f32 / self.total_ms as f32) * 100.0).clamp(0.0, 100.0)
    }

    /// Formatted `MM:SS` display using ceiling seconds so "25:00" shows at the start.
    pub fn formatted_time(&self) -> String {
        let total_seconds = self.remaining_ms.div_ceil(1000);
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        format!("{minutes:02}:{seconds:02}")
    }

    /// Number of dots to fill in the current long-break cycle (0..sessions_before_long_break).
    pub fn cycle_progress(&self) -> u32 {
        self.cycle_position
            .min(self.settings.sessions_before_long_break)
    }
}

fn duration_millis(duration: Duration) -> u64 {
    duration.as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_standard_pomodoro() {
        let state = PomodoroState::new(PomodoroSettings::default());
        assert_eq!(state.phase, TimerPhase::Focus);
        assert_eq!(state.status, TimerStatus::Idle);
        assert_eq!(state.formatted_time(), "25:00");
        assert_eq!(state.remaining_percent(), 100.0);
    }

    #[test]
    fn start_pause_and_reset_preserve_remaining_time() {
        let state_settings = PomodoroSettings::default();
        let mut state = PomodoroState::new(state_settings);
        let now = Instant::now();
        state.start(now);
        assert_eq!(state.status, TimerStatus::Running);
        let outcome = state.sync_deadline(now + Duration::from_secs(65));
        assert!(!outcome.completed());
        assert_eq!(state.formatted_time(), "23:55");
        state.pause(now + Duration::from_secs(65));
        assert_eq!(state.status, TimerStatus::Paused);
        assert_eq!(state.remaining_ms, 1435 * 1000);
        state.reset();
        assert_eq!(state.status, TimerStatus::Idle);
        assert_eq!(state.formatted_time(), "25:00");
    }

    #[test]
    fn tick_completes_focus_and_advances_to_short_break() {
        let mut state = PomodoroState::new(PomodoroSettings::default());
        state.start(Instant::now());
        let outcome = state.tick(Duration::from_secs(25 * 60));
        assert_eq!(outcome.phase_completed, Some(TimerPhase::Focus));
        assert_eq!(outcome.next_phase, Some(TimerPhase::ShortBreak));
        assert!(!outcome.auto_started);
        assert_eq!(state.phase, TimerPhase::ShortBreak);
        assert_eq!(state.status, TimerStatus::Idle);
        assert_eq!(state.completed_focus_sessions, 1);
        assert_eq!(state.cycle_position, 1);
        assert_eq!(state.formatted_time(), "05:00");
    }

    #[test]
    fn fourth_focus_leads_to_long_break_and_resets_cycle() {
        let mut state = PomodoroState::new(PomodoroSettings::default());
        for _ in 0..3 {
            state.start(Instant::now());
            state.tick(Duration::from_secs(25 * 60));
            state.skip(); // short break -> focus
        }
        assert_eq!(state.phase, TimerPhase::Focus);
        assert_eq!(state.cycle_position, 3);

        state.start(Instant::now());
        let outcome = state.tick(Duration::from_secs(25 * 60));
        assert_eq!(outcome.next_phase, Some(TimerPhase::LongBreak));
        assert_eq!(state.phase, TimerPhase::LongBreak);
        assert_eq!(state.formatted_time(), "15:00");
        assert_eq!(state.completed_focus_sessions, 4);

        state.start(Instant::now());
        let outcome = state.tick(Duration::from_secs(15 * 60));
        assert_eq!(outcome.next_phase, Some(TimerPhase::Focus));
        assert_eq!(state.cycle_position, 0);
        assert_eq!(state.completed_focus_sessions, 4);
    }

    #[test]
    fn auto_start_breaks_starts_next_break_immediately() {
        let settings = PomodoroSettings {
            auto_start_breaks: true,
            ..PomodoroSettings::default()
        };
        let mut state = PomodoroState::new(settings);
        state.start(Instant::now());
        let outcome = state.tick(Duration::from_secs(25 * 60));
        assert!(outcome.auto_started);
        assert_eq!(state.phase, TimerPhase::ShortBreak);
        assert_eq!(state.status, TimerStatus::Running);
    }

    #[test]
    fn skip_does_not_credit_focus_session() {
        let mut state = PomodoroState::new(PomodoroSettings::default());
        let next = state.skip();
        assert_eq!(next, TimerPhase::ShortBreak);
        assert_eq!(state.completed_focus_sessions, 0);
        assert_eq!(state.cycle_position, 0);
    }

    #[test]
    fn apply_settings_clamps_and_resets_current_phase() {
        let mut state = PomodoroState::new(PomodoroSettings::default());
        state.start(Instant::now());
        state.apply_settings(PomodoroSettings {
            focus_minutes: 0, // clamped to 1
            ..PomodoroSettings::default()
        });
        assert_eq!(state.settings.focus_minutes, 1);
        assert_eq!(state.status, TimerStatus::Idle);
        assert_eq!(state.formatted_time(), "01:00");
    }
}
