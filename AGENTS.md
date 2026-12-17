# AGENTS.md — Rust + GPUI + GPUI Kit 1.0 開發規範

本專案使用 **Rust + GPUI + GPUI Kit 1.0** 開發跨平台原生桌面應用程式（目標平台：macOS / Windows / Linux，並保留編譯至 Wasm 的可能性）。

## 1. 核心技術棧（強制要求）
- **語言**：Rust (2021 或 2024 edition)
- **底層渲染引擎**：`gpui`（Zed 官方獨立倉庫，Apache 2.0，直接呼叫 GPU 繪圖，目標 120 FPS / 8ms 幀預算）
- **上層 UI 元件庫**：`gpui-kit`（1.0 穩定版，內建 75+ 商用元件）
- **動態外掛（選用）**：`gpui-shell`（若專案需要動態載入 JavaScript 插件）
- **禁止使用**：Electron、Tauri、egui、iced、Flutter、React/Vue 前端框架。

## 2. 動手前必做（防止憑舊記憶寫錯 API）
1. 先檢查本機 `Cargo.toml` 中的 `gpui` 與 `gpui-kit` 版本號。
2. 撰寫 UI 元件前，優先查閱官方倉庫或專案內附的 Agent 文件與 Skills，確認最新的 `Render`、`View`、`Context<T>`、`Entity` 與 borrow checker 寫法。
3. 切勿混用舊版 Zed 內部耦合時期的 `gpui` API 簽名。

## 3. UI 與架構編碼慣例
- **樣式寫法**：採用 GPUI 類似 Tailwind 的鏈式呼叫（builder pattern），例如 `.flex().flex_col().gap_2().p_4().bg(...)`。
- **狀態與重繪**：不依賴虛擬 DOM；透過修改結構體狀態並呼叫 `cx.notify()` 觸發 GPU 重繪。
- **元件複用**：按鈕、表單、表格、對話框、分頁、側邊欄等優先使用 `gpui-kit` 1.0 現成元件，避免從頭手刻基礎互動元件。
- **非阻塞主執行緒**：檔案 I/O、網路請求、繁重運算必須丟進背景 task（`cx.background_executor().spawn(...)`），確保主渲染執行緒流暢。

## 4. 開發與驗證流程（嚴格遵守）
每次實作新功能時，按以下順序推進：
1. **最小可編譯階段（MVP）**：先建立 `Cargo.toml` 與 `src/main.rs`，只建立空白視窗與單一 `gpui-kit` 元件。
2. **編譯驗證**：執行 `cargo check` 與 `cargo build`，確認零錯誤後再繼續堆疊功能。
3. **漸進式開發**：一次只實作一個功能模組（例如先做版面配置 -> 再接資料狀態 -> 最後加事件與檔案讀寫）。
4. **交付前檢查**：執行 `cargo fmt --check`、`cargo check`、`cargo clippy --all-targets -- -D warnings` 與 `cargo test` 並修復所有錯誤與警告。

## 5. 輸出與溝通風格
- 修改程式碼後，簡要列出變更的檔案與驗證指令結果。
- 若遇到編譯錯誤，直接針對錯誤訊息定位修正，避免整檔重寫。

## 6. 進階規範（狀態生命週期、外掛、Wasm 與安全）

### 6.1 GPUI 狀態與生命週期規則
- **單一真實來源**：每個面板/視窗的核心狀態由 `Entity<T>` 持有；避免多處複製同一份可變狀態。
- **訂閱管理**：使用 `cx.observe(...)` / `cx.subscribe(...)` 取得 `Subscription` 時，必須保存在 View 結構體欄位中，防止被提前 drop 或造成記憶體洩漏。
- **純渲染函式**：`Render::render` 內禁止同步檔案讀寫、阻塞等待、無限配置或直接 `.await`；狀態更新完畢記得呼叫 `cx.notify()`。
- **避免自借用衝突（Borrow panic）**：在操作同一個 `Entity<T>` 前先 `read` / `update` 縮小作用域，切勿同時持有長生命週期 borrow 再呼叫 `cx.notify()` 或更新同一 Entity。

### 6.2 GPUI Kit 1.0 設計系統規則
- 顏色、間距、圓角、字級、陰影一律透過 `gpui-kit` 的 Theme / Design Tokens 取得，禁止在 View 中硬編碼 hex 色碼或魔法數值。
- 基礎互動元件（Button、TextField、Select、Dialog、Tabs、Table 等）必須優先採用 `gpui-kit` 1.0；僅當需求特殊時才在 `components/` 進行薄封裝，且維持一致的鍵盤與主題行為。
- 大型列表與表格需啟用虛擬化或分頁，避免在一次 `render()` 中建立數千個元件造成掉幀（120 FPS 目標要求單幀 ≤ 8ms）。

### 6.3 動態 JS 插件規範（`gpui-shell`）
- 每個插件必須具備獨立目錄、`plugin.toml`（manifest）與明確宣告的權限清單。
- 插件只能透過受限的 Host API / Command 與主程式互動；禁止插件直接存取宿主檔案系統或執行任意 OS 命令。
- 必須為插件執行加上錯誤隔離與逾時/重載保護：單一插件拋錯或卡死不得導致主 UI 崩潰退出。
- 插件變更後需更新範例插件測試與載入失敗（壞 Manifest / 語法錯誤）的回歸測試。

### 6.4 Wasm 相容與條件編譯規範
- 領域邏輯保持平台無關；平台特化功能透過 trait/adapter 封裝。
- 使用 `#[cfg(target_arch = "wasm32")]` 與 `#[cfg(not(target_arch = "wasm32"))]` 分離瀏覽器與原生實作，禁止把原生專屬 API（如 std 檔案路徑操作）洩漏進共用 UI 元件。
- 若瀏覽器端不支援某功能，UI 必須明確顯示停用狀態或說明，禁止靜默失敗。
- 涉及 Wasm 建置時，每次主要變更後須執行 `cargo check --target wasm32-unknown-unknown`（或專案定義的 wasm target）。

### 6.5 錯誤處理與日誌
- 領域層與應用層分開定義錯誤型別；禁止在 UI 互動流程中使用 `.unwrap()` / `.expect()` 處理可預期的外部錯誤（檔案不存在、網路逾時、插件解析失敗）。
- 背景任務錯誤需透過 `tracing` 記錄，並以非阻塞方式回報到 UI（如狀態列或 Toast），不可靜默吞錯。

## 7. 常用指令速查（依實際專案補齊）
```bash
source "$HOME/.cargo/env"       # 若新 shell 找不到 rustc/cargo
cargo check                     # 快速型別與編譯檢查
cargo build                     # 除錯建置
cargo build --release           # 效能/發布建置（驗證 120 FPS 基準）
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo test                      # 單元測試與 #[gpui_kit::test]
# 若啟用 Wasm：
cargo check --target wasm32-unknown-unknown
```

## 8. 禁止事項（Never List）
- 禁止引入 Electron / Tauri / egui / iced / Flutter / React / Vue 等替代框架或混搭。
- 禁止在未查證當前 `Cargo.lock` 版本的情況下憑舊版 GPUI 記憶撰寫 API。
- 禁止在主渲染執行緒執行同步阻塞 I/O 或重運算。
- 禁止在 `render()` 中直接修改狀態卻忘記 `cx.notify()`，或於 `render()` 中觸發狀態變更導致無限重繪。
- 禁止未經驗證即宣稱完成；至少須通過 `cargo check`、`cargo clippy` 與相關 `cargo test` 後才可回報完成。

## 9. 已驗證的 GPUI Kit 1.0 實戰經驗（詳見 `docs/DEV_NOTES.md`）
- **Trait 必須明確 import**：`ButtonVariants`（按鈕變體）、`Sizable`（尺寸）、`ActiveTheme`（`cx.theme()`）、`WindowExt`（通知/對話框）、`FluentBuilder`（`.when_some()`）、`AppContext`（`cx.new`）、`InteractiveElement`（`.id()`）、`TaskExt`（`detach_and_log_err`）、`StyledExt`（`.v_flex()`/`.h_flex()`）。
- **ElementId 限制**：不支援 `(&str, &str)` tuple；重複元件請使用穩定索引 `(&str, usize/u32/u64)` 或 domain id。
- **資產與 Icon**：啟動須 `.with_assets(gpui_kit::assets::Assets)`，否則 `IconName` 圖示不顯示。
- **非同步與視窗互動**：計時迴圈使用 `cx.spawn_in(window, ...)` + `this.update_in(cx, |this, window, cx| ...)`，並把 `Task` 存於 View 欄位避免提前 drop；檔案 I/O 用 `cx.background_executor().spawn(...)`。
- **測試**：`dev-dependencies` 啟用 `gpui-kit` 的 `test-support` feature，UI 測試巨集為 `#[gpui_kit::test]`；純狀態測試方法可標 `#[cfg(test)]` 避免非測試 build 的 `dead_code` 警告。
- **Clippy**：Edition 2024 + `-D warnings` 下巢狀 `if let` 須改用 let-chain，避免 `collapsible_if`。
- **視覺 Token**：`ProgressCircle` 值域為 `0.0..=100.0`；大字級用 `text_size(rems(...))`；全數顏色取自 `cx.theme()`，禁止寫死 hex。
