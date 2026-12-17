# 蕃茄時鐘（Pomodoro GPUI）

使用 **Rust + GPUI + GPUI Kit 1.0** 開發的跨平台原生桌面蕃茄時鐘應用程式（macOS / Windows / Linux）。

> **技術背景**：Zed 官方已將底層 GPU 渲染引擎 **GPUI** 獨立拆倉並切換至 Apache 2.0；上層框架 **GPUI Kit 1.0** 提供 75+ 開箱元件、Design Tokens、原生 120 FPS GPU 渲染與 Wasm 支援。

---

## 功能特色

- **標準蕃茄工作法**：專注（預設 25 分）→ 短休息（5 分）→ 每 4 顆蕃茄後長休息（15 分）。
- **圓形進度倒數環**：封裝 GPUI Kit 1.0 `ProgressCircle`，依階段顯示主題語意色。
- **完整計時控制**：開始 / 暫停 / 繼續 / 重置 / 跳過，以及手動切換階段。
- **鍵盤快捷鍵**：
  - `Space`：開始 / 暫停
  - `R`：重置目前階段
  - `S`：跳過至下一階段
  - `T`：切換深色 / 淺色主題
  - `Cmd+,` / `Ctrl+,`：開關設定頁；`Esc` 返回計時主畫面
- **可自訂設定**：四段時間長度、長休息間隔、自動開始休息/專注、完成通知開關（含輸入驗證與範圍夾限）。
- **本機持久化**：設定與已完成蕃茄數以原子寫入儲存於平台設定目錄（`pomodoro-gpui/state.json`），背景執行不阻塞 UI。
- **階段完成通知**：透過 GPUI Kit 內建通知系統即時提醒。

---

## 快速開始

需求：Rust Stable（已通過 `rustc 1.100.1` 驗證）與 macOS / Windows / Linux 桌面環境。

```bash
# 執行應用程式
cargo run

# 開發驗證
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test

# 發布建置
cargo build --release
```

---

## 專案結構

```text
.
├── AGENTS.md                      # AI Agent 協作開發規範
├── SPEC.md                        # 完整開發規格書
├── docs/DEV_NOTES.md              # GPUI Kit 1.0 開發與測試經驗備忘
├── Cargo.toml                     # Rust + gpui-kit 1.0 依賴設定
├── src/
│   ├── main.rs                    # 入口、視窗初始化、快捷鍵與主題
│   ├── app.rs                     # Root View、計時迴圈、設定與事件
│   ├── state.rs                   # 蕃茄狀態機與單元測試
│   ├── components/                # 自訂業務元件（timer_ring.rs）
│   └── services/                  # 持久化服務（persistence.rs）
├── CONTRIBUTING.md                # 貢獻指引
└── LICENSE                        # Apache License 2.0
```

---

## 授權條款

本專案採用 [Apache License 2.0](./LICENSE) 授權。
