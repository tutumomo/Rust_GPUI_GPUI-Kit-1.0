# Rust + GPUI + GPUI Kit 1.0 開發規格與 AGENTS.md 範本

本倉庫提供使用 **Rust + GPUI + GPUI Kit 1.0** 開發跨平台原生桌面應用程式（macOS / Windows / Linux，並保留 Wasm 瀏覽器端編譯能力）的完整開發規格書與 AI Agent 協作規範範本。

> **技術背景**：隨著 Zed 官方將底層 GPU 渲染引擎 **GPUI** 獨立拆倉並切換至 Apache 2.0，上層框架 **GPUI Kit 1.0** 正式發布穩定版（內建 75+ 開箱元件、`gpui-shell` 動態 JS 插件運行時、原生 120 FPS GPU 直出與 Wasm 支援），提供開發者一套輕量、高效能且適合結合 AI Agent 協作的原生跨平台桌面開發方案。

---

## 倉庫文件導覽

| 檔案 | 說明 |
|---|---|
| [`AGENTS.md`](./AGENTS.md) | **AI Agent 開發規範範本**：核心技術棧、動手前查核 API 守則、GPUI / GPUI Kit 1.0 編碼慣例、狀態生命週期、JS 插件沙箱與 Wasm 條件編譯規範、驗證流程與 Never List。 |
| [`SPEC.md`](./SPEC.md) | **完整開發規格書範本**：專案資訊與目錄結構、產品需求與驗收表、分層架構、UI/UX 與 Design Tokens 規範、`gpui-shell` 插件規格、Wasm 相容矩陣、測試與 CI、跨平台打包、里程碑與風險對策。 |
| [`CONTRIBUTING.md`](./CONTRIBUTING.md) | 貢獻與文件更新指引。 |
| [`LICENSE`](./LICENSE) | Apache License 2.0。 |

---

## 如何使用本範本

1. 複製或 fork 本倉庫作為新桌面應用程式的起始專案。
2. 依實際產品需求，填寫 `SPEC.md` 中的：
   - 「專案名稱」與「目標平台」
   - 核心使用者故事（P0 / P1 / P2）與 Non-Goals
   - 是否啟用 `gpui-shell` 動態 JS 插件與 Wasm 瀏覽器端支援
3. 確認本機 `Cargo.toml` 實際鎖定的 `gpui`、`gpui-kit`、`gpui-shell` 版本與 API 後，再依 `AGENTS.md` 的 **MVP → 編譯驗證 → 漸進式開發 → 交付前檢查** 流程推進。
4. 將 `AGENTS.md` 放在專案根目錄，供 AI Coding Agent（Antigravity、Claude Code、Codex 等）自動讀取並遵循。

---

## 核心技術棧

- **語言**：Rust (2021 / 2024 edition)
- **渲染引擎**：`gpui`（Zed 官方開源、Apache 2.0、GPU 直接繪製，目標 120 FPS / ≤ 8ms 幀預算）
- **UI 元件庫**：`gpui-kit` 1.0（75+ 商用元件、Theme / Design Tokens）
- **動態插件（選用）**：`gpui-shell`（JavaScript 插件運行時與權限隔離）
- **跨平台目標**：macOS / Windows / Linux + Wasm（`wasm32-unknown-unknown`，選用）

---

## 快速開始（專案初始化後）

```bash
cargo check
cargo build
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo test
```

---

## 授權條款

本專案採用 [Apache License 2.0](./LICENSE) 授權。
