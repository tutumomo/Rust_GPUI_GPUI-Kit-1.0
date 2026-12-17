# 開發與測試經驗備忘（GPUI Kit 1.0）

> 本文件記錄蕃茄時鐘（`pomodoro-gpui`）首輪開發與驗證中實際遇到、已驗證的工程經驗，供後續開發與 AI Agent 協作參考。

## 1. 開發環境與工具鏈

- 本機初始環境可能沒有 `rustc` / `cargo` 在預設 PATH：
  - 透過 rustup 安裝 stable（本輪為 `rustc 1.100.1`，支援 Edition 2024）。
  - 每個新 shell 執行 cargo 前先 `source "$HOME/.cargo/env"`。
- `Cargo.toml` 使用 `edition = "2024"`，`gpui-kit = "1"` 實際鎖定：
  - `gpui 0.3.0`（Zed 獨立倉庫）
  - `gpui-kit 1.0.0`
  - `gpui-component 1.0.0`、`gpui-base 1.0.0`、`gpui-kit-assets 1.0.0`
- 不確定 API 時，直接查 `~/.cargo/registry/src/index.crates.io-*/` 內對應 crate 原始碼，比憑印象寫更可靠。

## 2. GPUI Kit 1.0 API 實戰備忘

### 必要 Trait Import（漏掉會報 method not found）

| 能力 | 需要的 import |
|---|---|
| `.v_flex()` / `.h_flex()` | `gpui_kit::base::StyledExt as _`（或改用 `.flex().flex_col()`） |
| `Button::primary/outline/ghost/danger` | `gpui_kit::component::button::ButtonVariants as _` |
| `.small()` / `.large()` 尺寸 | `gpui_kit::component::Sizable as _` |
| `cx.theme()` 讀取語意色 | `gpui_kit::component::ActiveTheme as _` |
| `window.push_notification` / `open_dialog` | `gpui_kit::component::WindowExt as _` |
| `.when_some()` / `.when()` | `gpui_kit::prelude::FluentBuilder as _` |
| `cx.new(...)` | `gpui_kit::AppContext as _` |
| `div().id(...)` | `gpui_kit::InteractiveElement as _` |
| `Task::detach_and_log_err(cx)` | `gpui_kit::TaskExt as _` |

### 元件與識別字

- `ElementId` 支援 `&str`、`(&str, usize/u32/u64/EntityId)`，**不支援 `(&str, &str)`**；重複按鈕請用索引或穩定 domain id，例如 `("phase-tab", ix)`。
- 開啟視窗務必 `.with_assets(gpui_kit::assets::Assets)`，否則預設 Lucide 圖示（`Play`、`Pause`、`RefreshCw`、`ArrowRight`、`Settings`、`Sun`、`Moon` 等）會空白。
- `ProgressCircle::new(id)` 的 `.value(...)` 接受 `0.0..=100.0`；可 `.w(rems(...))`、`.h(rems(...))` 調整大小，並透過 `.child(...)` 將文字置中放在環內。
- GPUI 內建字級只到 `text_3xl()`；更大字級使用 `.text_size(rems(3.4))`，維持 rem 可縮放性。
- 顏色一律取自 `cx.theme()`（`background`, `foreground`, `muted_foreground`, `border`, `primary`, `success`, `info`, `danger`），禁止在 UI 硬編碼色碼；僅初始視窗邊界使用 `px(...)` 並註明平台邊界。

### 非同步、計時與視窗互動

- 需要同時更新 Entity 並取得 `&mut Window`（例如發送通知）時：
  - `cx.spawn_in(window, async move |this, cx| { ... })` 取得 `WeakEntity<Self>` 與 `AsyncWindowContext`。
  - 迴圈中呼叫 `this.update_in(cx, |this, window, cx| { ... })` 更新狀態、呼叫 `window.push_notification(...)` 與 `cx.notify()`。
- 長時間執行的 `Task`（如計時迴圈）必須保存於 View 欄位（如 `_timer_task: Task<()>`），否則任務離開作用域即被取消；一次性任務可 `.detach()`。
- 檔案 I/O 以 `cx.background_executor().spawn(async move { ... }).detach()` 執行，不阻塞 UI 執行緒。
- 倒數計時使用牆鐘截止時間 `Instant`（`running_deadline`）而非累加 tick，避免視窗休眠或排程延遲造成漂移。

### 狀態管理與設定表單

- 設定表單採 **draft state**：`Input` 數值與 `Switch` 皆先寫入暫存欄位，按下「儲存設定」才校驗並套用至 `PomodoroState` 與持久化；按「取消 / 返回」即捨棄，避免開關即時生效與取消語意衝突。
- 主題切換屬即時預覽，直接 `Theme::change(ThemeMode::Dark/Light, Some(window), cx)` 並持久化。
- 啟動時背景讀取持久化資料完成後，僅在 `state.status == Idle` 時套用，避免覆蓋使用者搶先啟動的計時。

## 3. 測試與品質驗證經驗

- `dev-dependencies` 加入 `gpui-kit = { version = "1", features = ["test-support"] }`：
  - 首次 `cargo test` 會額外編譯測試相依（本機約 1–2 分鐘），後續執行僅需數秒。
  - GPUI 互動測試巨集為 `#[gpui_kit::test]`（不是 `#[gpui::test]`）。
- 狀態機純邏輯（`src/state.rs`）與持久化（`src/services/persistence.rs`）分開撰寫單元測試：
  - 決定性 `tick(Duration)` 測試方法標記 `#[cfg(test)]`，避免非測試 build 出現 `dead_code` 警告。
  - 持久化測試使用系統暫存目錄並於結束後清理。
- 本專案 `edition = "2024"` + Rust 1.100 + `clippy -D warnings` 會檢查 `clippy::collapsible_if`，巢狀 `if let` 搭配條件請用 let-chain 寫法：
  ```rust
  if let Some(completed) = outcome.phase_completed
      && self.state.settings.notify_on_complete
  { ... }
  ```
- 交付前完整驗證順序：
  ```bash
  source "$HOME/.cargo/env"
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test
  cargo build
  ```
- 原生 GUI 冒煙測試：
  ```bash
  (./target/debug/pomodoro-gpui > /tmp/pomodoro_run.log 2>&1 & PID=$!; sleep 3; kill -0 $PID && kill $PID)
  ```
  啟動時可能出現 `gpui-kit-font-that-is-not-installed` 的 `WARN`，屬 GPUI Kit 字型探測的正常訊息，非錯誤。
- 注意：`rtk` 會壓縮終端輸出；需要完整診斷輸出時可加 `rtk bypass` 或將輸出導向檔案再讀取。
