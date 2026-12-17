# 專案開發規格書（SPEC.md）

> 本規格書依據《Rust 跨平台 UI 框架 GPUI Kit 1.0 正式發布》技術方向與實際產品需求撰寫，須與根目錄 `AGENTS.md` 搭配使用。

## 專案資訊
- **專案名稱**：[請填入專案名稱，例如：my-gpui-app]
- **目標平台**：Windows / macOS / Linux（視需要支援 Wasm）
- **架構規範**：嚴格遵守根目錄的 `AGENTS.md`（Rust + `gpui` + `gpui-kit` 1.0）
- **技術願景**：以 Zed 開源 GPU 渲染引擎 `gpui`（Apache 2.0）與 `gpui-kit` 1.0（75+ 元件）打造 120 FPS 原生桌面體驗，並視需要透過 `gpui-shell` 擴充動態 JS 插件、透過 Wasm 支援瀏覽器端運行。
- **授權條款**：[請填入，例如：MIT / Apache-2.0]

## 預計目錄結構
```text
my-gpui-app/
├── AGENTS.md          # 智慧體開發規範
├── SPEC.md            # 本規格書
├── Cargo.toml         # 依賴管理 (gpui, gpui-kit, serde, tokio/smol 等)
├── Cargo.lock         # 鎖定完整依賴樹，禁止隨意漂移
├── rust-toolchain.toml# 鎖定 Rust 版本與 targets
├── src/
│   ├── main.rs        # 應用程式入口、視窗初始化與全域主題設定
│   ├── app.rs         # 主介面 Root View 與版面骨架
│   ├── state.rs       # 核心資料結構與狀態管理
│   ├── components/    # 自訂業務元件（封裝 gpui-kit 元件）
│   ├── services/      # 背景任務、檔案 I/O、API 呼叫
│   └── platform/      # Native / Wasm 平台差異化介面（Adapter）
├── plugins/           # （選用）gpui-shell 動態 JS 插件目錄
│   └── example-hello/ # 範例插件（plugin.toml + index.js）
├── assets/            # 圖示、字型、預設主題設定
└── tests/             # 整合測試與回歸測試
```

---

## 1. 產品需求與範圍（依專案填寫）

### 1.1 核心使用者故事
| 編號 | 優先級 | 使用者故事 | 驗收條件 |
|---|---|---|---|
| US-01 | P0 | 作為使用者，我能快速啟動應用並看到主工作區 | 冷啟動至首幀可互動 ≤ 500ms；顯示完整 Shell 佈局 |
| US-02 | P0 | 作為使用者，我能以鍵盤與滑鼠操作主要功能 | 主要操作可透過 `gpui-kit` 元件與 Command Palette 完成 |
| US-03 | P0 | 作為使用者，我能在切換頁面與主題時獲得流暢動畫 | 連續操作維持 60–120 FPS，無明顯卡頓 |
| US-04 | P1 | 作為使用者，我的設定與工作區狀態在重啟後保留 | 重啟後還原視窗尺寸、主題、面板佈局與開啟項目 |
| US-05 | P1 | 作為進階使用者，我能載入並執行外部 JS 插件（選配） | 通過 manifest 驗證後載入；錯誤插件獨立隔離不影響主程式 |
| US-06 | P2 | 作為使用者，我能在瀏覽器透過 Wasm 開啟唯讀/核心檢視（選配） | Wasm 建置成功且核心檢視可用，不支援功能明確提示 |

### 1.2 非目標（Non-Goals）
- 不採用 Electron / Tauri / egui / iced / Flutter / Web 前端框架。
- [請列出本版本明確不做之項目]

---

## 2. 系統架構與模組規格

### 2.1 分層架構
1. **Presentation Layer（`app.rs`, `components/`）**
   - 僅負責 GPUI View 組裝、事件轉發與渲染。
   - 所有視覺元素優先來自 `gpui-kit` 1.0；客製元件置於 `components/` 並對外最小化介面。
2. **Application / State Layer（`state.rs`）**
   - 以 `Entity<T>` 管理核心狀態，透過 `Subscription` 管理跨元件事件訂閱。
   - 統一動作派發（Command / Action），讓快捷鍵、選單與 UI 按鈕共用同一入口。
3. **Domain Layer**
   - 純 Rust 資料結構、商業規則轉換與驗證；不依賴 GPUI 或平台 API。
4. **Infrastructure / Services Layer（`services/`）**
   - 檔案 I/O、設定讀寫、網路請求與背景任務。
   - 透過 `cx.background_executor().spawn(...)` 執行非阻塞運算，完成後回主執行緒更新狀態並觸發 `cx.notify()`。
5. **Platform Layer（`platform/`）**
   - 抽象原生系統與瀏覽器/Wasm 差異（檔案存取、剪貼簿、系統選單、持久化儲存）。

### 2.2 狀態與效能設計
- **重繪策略**：狀態變更後精準呼叫 `cx.notify()`；避免在 `render()` 中執行副作用。
- **非同步任務**：所有耗時操作皆為 async/background task；可取消的任務需支援取消或標記過期（避免舊結果覆蓋新狀態）。
- **120 FPS 效能預算**：
  - 單幀工作控制在 ≤ 8.33 ms（120Hz）；最低穩定 60 FPS（≤ 16.6 ms）。
  - 長列表/表格需分頁或虛擬化；避免在每幀重建大圖或重複解析設定檔。
  - 閒置時 CPU 使用率趨近 0%（事件驅動，禁止 busy-loop 輪詢）。

---

## 3. UI/UX 與設計系統規格（GPUI Kit 1.0）

### 3.1 版面骨架
- 標準主視窗骨架：
  - 頂部：標題列 / Toolbar / 主要操作按鈕
  - 左側：可折疊 Sidebar / 導航清單
  - 中央：主要工作區（Tabs / Panels / 內容區）
  - 右側（選配）：Inspector / Drawer
  - 底部：StatusBar（連線/背景任務狀態/版本提示）
- 全域入口：`CommandPalette`（可自訂快捷鍵，常見為 `Cmd/Ctrl+K`）。

### 3.2 設計 Token 與主題
- 色彩、間距、字體大小、圓角、陰影全部使用 `gpui-kit` 1.0 Theme / Design Tokens。
- 支援 Light / Dark 主題無縫切換；必要時支援 High Contrast。
- 禁止在 View 層寫死色碼（如 `rgb(0xff00ff)`）或未經 Token 化的魔法間距。

### 3.3 元件選用與封裝準則
- 基礎元件（按鈕、輸入框、下拉選單、開關、對話框、分頁、提示、表格等）直接使用 `gpui-kit` 1.0 現成元件。
- 只有當業務需要複合組合（例如帶狀態標籤的檔案列、專屬卡片）時才在 `components/` 封裝，不得重新發明基礎互動元件。
- 若 `gpui-kit` 1.0 缺少特定複雜元件，優先確認是否可由現有元件組合；必要時另案評估補充方案，但主題須維持一致。

### 3.4 鍵盤、焦點與無障礙
- 主要流程須可用鍵盤完成（Tab 順序、Enter 確認、Esc 關閉浮層/取消對話框）。
- 快捷鍵跨平台映射（macOS 使用 `cmd`，Windows/Linux 使用 `ctrl`）。
- 互動元件需具備清楚焦點指示與 tooltip / 文字標籤。

---

## 4. 動態 JS 插件規格（`gpui-shell`，選用）

### 4.1 插件結構與 Manifest
每個插件位於 `plugins/<plugin-id>/`，至少包含：
```toml
# plugin.toml
[plugin]
id = "com.example.hello"
name = "Hello Plugin"
version = "0.1.0"
entry = "index.js"
api_version = "1.0"

[permissions]
fs_read = false
fs_write = false
network = false
ui_commands = ["command.register", "notification.show"]
```

### 4.2 運行時邊界與安全
- **最小權限原則**：未在 `plugin.toml` 宣告的權限一律拒絕；執行期禁止提權。
- **RPC / Host API 限制**：插件透過受控橋接層呼叫宿主命令，所有輸入驗證、大小限制與逾時皆由宿主端強制執行。
- **異常隔離**：插件初始化失敗、執行期例外、無限迴圈或逾時，僅標記該插件為失敗/停用並記錄日誌，不得拖垮主 UI 或導致進程崩潰。
- **生命週期**：`Discover → Validate → Load → Activate → Deactivate → Unload`；支援開發模式安全重載（選配）。

---

## 5. Wasm / 瀏覽器端相容規格（選用）

- **條件編譯**：平台相關實作使用 `#[cfg(target_arch = "wasm32")]` 與 `#[cfg(not(target_arch = "wasm32"))]` 分流；核心邏輯保持平台無關。
- **平台能力矩陣**：啟動前先列明「桌面 vs 瀏覽器」支援差異（例如本地檔案系統、多視窗、系統 Tray、子行程）。
- **降級體驗**：瀏覽器端不支援的能力須在 UI 顯示停用狀態與清楚說明，禁止靜默失敗。
- **建置驗證**：CI 須驗證 `wasm32` 目標可編譯通過（若啟用 Wasm 支援）。

---

## 6. 服務、資料與持久化規格

- **設定檔**：使用 `serde` + JSON/TOML 序列化；具 schema/version 欄位以便日後遷移。
- **原子寫入**：本機寫入設定或工作區狀態採「寫暫存檔再重新命名」策略，避免中斷損毀。
- **背景任務管理**：
  - 檔案 I/O、HTTP 請求、解析任務皆於背景 task 執行。
  - 長時間任務需支援狀態回報（狀態列 / Progress）與錯誤提示（Toast / 錯誤對話框）。
- **日誌**：以 `tracing` 記錄關鍵啟動、插件與背景任務錯誤，不輸出敏感憑證或個資。

---

## 7. 開發流程、測試與 CI 檢查

### 7.1 本地驗證指令（每次交付前必跑）
```bash
cargo fmt --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
# 若啟用 Wasm：
cargo check --target wasm32-unknown-unknown
```

### 7.2 測試策略
| 層級 | 範圍 | 工具 |
|---|---|---|
| 單元測試 | Domain 規則、解析、序列化、插件 manifest 驗證 | `cargo test` |
| GPUI 狀態測試 | `Entity<T>` 狀態轉換、async task 完成後通知、命令派發 | `#[gpui::test]` |
| 整合測試 | 設定讀寫、工作區還原、錯誤插件隔離 | `tests/` |
| 手動/視覺驗收 | 120 FPS 流暢度、鍵盤操作、各平台視窗與主題切換 | 人工/錄影/截圖 |

### 7.3 CI 管線
- 跨平台矩陣（至少主要目標平台）執行 `fmt`、`clippy`、`test`。
- 鎖定 `Cargo.lock`；未經獨立審查不得自動升級 `gpui` / `gpui-kit` / `gpui-shell`。

---

## 8. 建置、打包與發布

- Release profile 建議啟用 LTO、最佳化與符號精簡（依目標平台調整）。
- macOS：`.app` bundle + Codesign/Notarization（若對外發布）。
- Windows：`.exe` / MSI 或安裝器 + 簽章。
- Linux：`.AppImage` / `.deb` / `.rpm`（擇一或以上）。
- 發布前效能基準：冷啟動時間、閒置記憶體、動畫 FPS 記錄於 Release Notes。

---

## 9. 里程碑規劃

| 階段 | 工作內容 | 驗收標準 |
|---|---|---|
| M0 最小可行視窗 | 初始化 `Cargo.toml`、`main.rs`、空視窗 + 單一 `gpui-kit` 元件 | `cargo check` / `cargo build` 零錯誤並可啟動 |
| M1 Shell 與設計系統 | 完成版面骨架、Theme 切換、`gpui-kit` 1.0 核心元件接線 | 主題與鍵盤導航可用；無硬編碼樣式值 |
| M2 核心功能 | 完成 P0 使用者故事、`state.rs` 與 `services/` | P0 驗收條件全數通過；背景 I/O 不阻塞 UI |
| M3 外掛與 Wasm（選配） | 完成 `gpui-shell` 插件宿主、範例插件、Wasm 條件編譯 | 異常插件隔離測試通過；目標平台/Wasm 可建置 |
| M4 打磨與發布 | 效能優化、記憶體/掉幀檢查、打包與文件 | 達 60–120 FPS 目標；CI 全綠；可交付安裝包 |

---

## 10. 風險與待確認事項

### 風險與對策
| 風險 | 對策 |
|---|---|
| GPUI API 變動頻繁 | 鎖定 `Cargo.lock` 與版本號；集中封裝 UI 基礎設施；每次動手前先查當前版本 API |
| 插件安全與當機風險 | Manifest 權限白名單、逾時/大小上限、異常隔離與自動停用 |
| 跨平台差異（字型/快捷鍵/視窗行為） | 依賴平台抽象層；CI 覆蓋各目標平台建置與煙霧測試 |
| 複雜元件不足 | 先以 `gpui-kit` 1.0 組合實現；高複雜度元件另行獨立模組評估且統一 Theme |

### 待確認事項（請依實際需求補齊）
1. 目標應用類型與完整 P0/P1 功能清單。
2. 首發平台（Windows / macOS / Linux 優先順序）與是否需要 Wasm 瀏覽器版。
3. 是否需要 `gpui-shell` JS 插件，以及需開放哪些 Host API。
4. 是否有既有設計系統、主題色或資料格式需相容。
