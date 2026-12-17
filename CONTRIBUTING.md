# 貢獻指南（Contributing）

感謝你願意貢獻本專案！本倉庫維護的是 **Rust + GPUI + GPUI Kit 1.0** 的開發規格與 `AGENTS.md` 範本。

## 回報問題或建議

歡迎透過 GitHub Issues 提出：
- 規格書或 `AGENTS.md` 中過時、不清楚或與實際 GPUI / GPUI Kit 1.0 API 不符的地方
- 缺少的架構/外掛/Wasm/打包最佳實踐
- 範例專案結構或測試策略改善建議

回報時請盡量附上：
- 參考的 `gpui` / `gpui-kit` / `gpui-shell` 版本號或官方文件連結
- 預期行為與目前文件描述差異

## 提交 Pull Request

1. Fork 本倉庫並建立新分支（例如 `docs/update-plugin-spec`）。
2. 修改 `SPEC.md` 或 `AGENTS.md` 時，維持繁體中文一致性與清晰標題層級。
3. 涉及 API 範例變更時，請對照當前鎖定的 `Cargo.lock` 與官方文件確認簽名。
4. PR 說明請列出變更目的與影響章節。

## 文件風格慣例

- 技術名詞維持通用大小寫（`GPUI`、`Rust`、`WebAssembly`、`Entity<T>`、`cx.notify()`）。
- 指令與程式碼區塊加上語言標記（`bash`、`toml`、`rust`、`text`）。
- 新規則請與既有章節編號與語氣一致。
