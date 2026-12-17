# 專案開發規格書（SPEC.md）

> 本規格書依據《Rust 跨平台 UI 框架 GPUI Kit 1.0 正式發布》技術方向與實際產品需求撰寫，須與根目錄 `AGENTS.md` 搭配使用。

## 專案資訊
- **專案名稱**：`pomodoro-gpui`（蕃茄時鐘）
- **目標平台**：macOS / Windows / Linux（保留未來編譯至 Wasm 的可能性）
- **架構規範**：嚴格遵守根目錄的 `AGENTS.md`（Rust + `gpui` + `gpui-kit` 1.0）
- **技術願景**：以 Zed 開源 GPU 渲染引擎 `gpui`（Apache 2.0）與 `gpui-kit` 1.0（75+ 元件）打造 120 FPS 原生桌面體驗的輕量蕃茄時鐘。
- **授權條款**：Apache-2.0

## 預計目錄結構
```text
Rust_GPUI_GPUI-Kit-1.0/
├── AGENTS.md                 # 智慧體開發規範
├── SPEC.md                   # 本規格書
├── README.md                 # 專案說明與操作指南
├── Cargo.toml                # 依賴管理 (gpui-kit, serde, serde_json, tracing, dirs)
├── Cargo.lock                # 鎖定完整依賴樹
├── src/
│   ├── main.rs               # 應用程式入口、視窗初始化、快捷鍵與全域主題設定
│   ├── app.rs                # 主介面 Root View、計時任務迴圈、事件與設定表單
│   ├── state.rs              # 核心資料結構、蕃茄狀態機與單元測試
│   ├── components/
│   │   ├── mod.rs
│   │   └── timer_ring.rs     # 圓形倒數計時環（封裝 gpui-kit ProgressCircle）
│   └── services/
│       ├── mod.rs
│       └── persistence.rs    # 原子寫入設定與每日統計持久化服務
├── plugins/                  # （選用，目前未啟用）gpui-shell 動態 JS 插件目錄
├── assets/                   # （選用）自訂圖示、字型與資源
└── tests/                    # （選用）整合測試
```

---

## 1. 產品需求與範圍

### 1.1 核心使用者故事
| 編號 | 優先級 | 使用者故事 | 驗收條件 |
|---|---|---|---|
| US-01 | P0 | 作為使用者，我能快速啟動應用並看到蕃茄時鐘主介面 | 冷啟動顯示 440×720 視窗，包含標題列、階段切換、圓形倒數環與控制按鈕 |
| US-02 | P0 | 作為使用者，我能進行標準蕃茄工作法計時（專注 25 分 / 短休息 5 分 / 長休息 15 分） | 可 Start/Pause/Resume/Reset/Skip；每 4 顆蕃茄後自動進入長休息 |
| US-03 | P0 | 作為使用者，我能清楚看到剩餘時間、進度環、階段提示與已完成蕃茄數 | 剩餘時間以 `MM:SS` 顯示；倒數環平滑遞減；顯示週期圓點與完成統計 |
| US-04 | P1 | 作為使用者，我能自訂計時長度、長休息間隔、自動開始與通知開關 | 設定頁表單可輸入並驗證範圍；儲存後即時套用並持久化 |
| US-05 | P1 | 作為使用者，我能切換深色/淺色主題且重啟後保留偏好 | 主題切換即時生效並存於本機設定檔 |
| US-06 | P1 | 作為使用者，我能用鍵盤快捷鍵操作計時器 | `Space` 開始/暫停、`R` 重置、`S` 跳過、`T` 切換主題、`Cmd/Ctrl+,` 開關設定、`Esc` 返回 |
| US-07 | P2 | 作為進階使用者，我能透過 `gpui-shell` 載入自訂 JS 插件 | 規劃中，v0.1 尚未啟用 |
| US-08 | P2 | 作為使用者，我能在瀏覽器透過 Wasm 使用蕃茄時鐘 | 規劃中，保留平台抽象以便未來擴充 |

### 1.2 非目標（Non-Goals）
- 不採用 Electron / Tauri / egui / iced / Flutter / Web 前端框架。
- v0.1 不包含雲端帳號同步、多人協作與系統常駐選單列模式。

---

## 2. 系統架構與模組規格

### 2.1 分層架構
1. **Presentation Layer（`app.rs`, `components/`）**
   - `PomodoroApp` 作為 Root View，負責組裝標題列、計時視圖與設定視圖。
   - 所有基礎元件使用 `gpui-kit` 1.0：`Button`, `Form`, `Field`, `Input`, `Switch`, `ProgressCircle`, `Notification`, `Theme`, `Icon`。
   - 客製元件 `TimerRing` 封裝 `ProgressCircle`，不重造基礎控制項。
2. **Application / State Layer（`app.rs`, `state.rs`）**
   - `PomodoroState` 為純狀態機，管理階段、狀態、剩餘毫秒、週期計數與設定。
   - 倒數以牆鐘截止時間（`Instant` deadline）計算，避免 UI 計時器漂移。
   - 每 100ms 的非同步 UI tick 更新畫面，狀態變更後呼叫 `cx.notify()`。
3. **Domain Layer（`state.rs`）**
   - `TimerPhase`、`TimerStatus`、`PomodoroSettings`、`ThemePreference`、`PersistedData`、`TickOutcome`。
   - 純 Rust 邏輯，具完整單元測試。
4. **Infrastructure / Services Layer（`services/persistence.rs`）**
   - 透過平台設定目錄（`dirs::config_dir()/pomodoro-gpui/state.json`）以原子 temp+rename 讀寫設定與統計。
   - 讀寫皆透過 `cx.background_executor().spawn(...)` 於背景執行，不阻塞 UI 主執行緒。
   - 讀檔失敗或格式損毀時回退預設值並記錄 `tracing::warn!`。

### 2.2 狀態轉換規則
- **開始 / 暫停 / 繼續**：`Idle/Paused → Running`（設定截止時間）；`Running → Paused`（凍結剩餘毫秒）。
- **重置**：回到目前階段完整時長並設為 `Idle`。
- **跳過**：不計入已完成專注數；依目前週期進度切換至對應階段。
- **階段完成**：
  - 專注完成 → `completed_focus_sessions += 1`、`cycle_position += 1`；達 `sessions_before_long_break` 進入 `LongBreak`，否則 `ShortBreak`。
  - 短休息完成 → `Focus`。
  - 長休息完成 → `cycle_position = 0`、進入 `Focus`。
  - 依 `auto_start_breaks` / `auto_start_focus` 決定是否自動開始下一階段。
  - 若 `notify_on_complete` 為真，透過 `window.push_notification` 顯示完成通知。
- **更新設定**：數值夾限於合法範圍（專注 1–180、短休息 1–60、長休息 1–120、間隔 1–12），重置目前階段計時。

### 2.3 效能設計
- `PomodoroState` 為輕量純資料結構；無大型配置或阻塞操作。
- 倒數環使用 `gpui-kit` 內建 GPU canvas `ProgressCircle`，配合每 100ms 更新保持流暢。
- 閒置時（`Idle`/`Paused`）不觸發 `cx.notify()`。

---

## 3. UI/UX 與設計系統規格（GPUI Kit 1.0）

### 3.1 視窗與版面
- 初始視窗 440×720，置中開啟，標題「蕃茄時鐘」。
- 主視圖由上而下：
  1. Header：標題、副標、主題切換與設定圖示按鈕。
  2. 階段選擇列：專注 / 短休息 / 長休息（primary 表示目前階段）。
  3. `TimerRing`：圓形倒數環，中心顯示階段、`MM:SS` 時間與狀態文字；專注使用 `primary`、短休息使用 `success`、長休息使用 `info`。
  4. 提示與統計：階段說明、週期進度圓點、今日完成顆數。
  5. 操作列：開始/暫停（primary）、重置（outline）、跳過（outline）。
  6. 快捷鍵提示文字。
- 設定視圖：`Form` + `Field` + `Input` 編輯四個數值欄位，三個 `Switch` 控制自動開始與通知，`footer` 提供取消/儲存按鈕，錯誤訊息以 `cx.theme().danger` 顯示。

### 3.2 主題與 Token
- 全部顏色取自 `cx.theme()`（`background`, `foreground`, `muted_foreground`, `border`, `primary`, `success`, `info`, `danger`）。
- 間距、尺寸、字級採 rem 相對單位（`p_6`, `gap_4`, `rems(...)`, `text_xs` 等）；僅初始視窗邊界使用物理 px。
- 支援 Light / Dark 即時切換並持久化。

---

## 4. 動態 JS 插件規格（`gpui-shell`，選用）
v0.1 暫不啟用 `gpui-shell`。未來啟用時須遵循 `AGENTS.md` 第 6.3 節：
- 插件獨立目錄 + `plugin.toml` 權限白名單。
- 僅透過受限 Host API 互動，異常與逾時隔離不影響主 UI。

---

## 5. Wasm / 瀏覽器端相容規格（選用）
- 核心狀態機與 UI 元件皆可獨立編譯邏輯；`persistence` 目前使用 `dirs` 與 std 檔案 I/O，若未來啟用 Wasm 目標，須抽出 `Storage` trait 並以 `#[cfg(target_arch = "wasm32")]` 提供瀏覽器本地儲存實作。

---

## 6. 測試與驗證

### 6.1 已實作測試
- `state.rs` 單元測試：預設值、開始/暫停/重置、專注完成與短/長休息轉換、第 4 顆蕃茄觸發長休息與週期重置、自動開始休息、跳過不計分、設定夾限與重置。
- `services/persistence.rs` 單元測試：JSON 存讀往返、檔案不存在或損毀時回退預設值。

### 6.2 本地驗證指令
```bash
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

---

## 7. 里程碑

| 階段 | 狀態 | 內容 |
|---|---|---|
| M0 最小可行視窗 | 已完成 | `Cargo.toml`、GPUI + GPUI Kit 1.0 初始化與可編譯視窗 |
| M1 Shell 與設計系統 | 已完成 | 標題列、主題切換、Token 樣式、版面骨架 |
| M2 核心功能 | 已完成 | 狀態機、圓形倒數環、控制列、設定表單、通知與持久化 |
| M3 擴充能力（選配） | 未開始 | `gpui-shell` JS 插件、Wasm 端 Storage Adapter |
| M4 發布打磨 | 未開始 | 圖示/應用打包、簽章、效能基準記錄 |
