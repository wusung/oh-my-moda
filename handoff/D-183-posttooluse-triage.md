**Task ID:** D-183（hook `tool_input` 欄位名稱；驗收項 #6）
**來源：** 驗收實測 D-183（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-183.md`）：#1～5、7、7b、8、9、9b～9d PASS；#6 FAIL（PostToolUse 不執行）
**Triage 日期：** 2026-12-26

## 判定

**不需修（#6）。** 理由：PostToolUse 未實作是已登錄的需求缺口，不是 D-183 的缺陷，範圍不在 D-183 內。

## 依據（已核對）

1. `crates/oh-my-moda-config/src/settings/hook_events.rs`：`SUPPORTED` 只有 Interrupt、PreToolUse、Stop；`UNSUPPORTED` 列出 PostToolUse。ommd 以警告告知不執行（QA #6 的警告文字與此相符）。
2. D-201（Deployed）已處理「設定不支援事件時要警告」，即本次看到的 `ommd does not support this event`。
3. 實作 PostToolUse 的需求是 SA-346（backlog：`Blocked`，規格 REQ-309 已備妥，批次 1 含 PostToolUse、PostToolUseFailure；等 D-196、D-202 合入）。
4. D-183 backlog 列的範圍寫「PreToolUse、PostToolUse 等所有帶 tool_input 的事件」，這句超出 D-183 的修正目標（`file_path` 欄位名稱）。D-183 的實際修正（`file_path`／`path` 並存、`updatedInput` 改寫）已由 #1～5、7、9 驗證通過。

## 要求 PM 處理（需求範圍，非 triage 裁定）

- 修改 D-183 範圍文字，刪去「PostToolUse 等」，註明 PostToolUse 由 SA-346 負責；或維持 D-183 不變、以 SA-346 的批次 1 驗收 PostToolUse。
- 不影響 D-183 的 Deployed 狀態判定（#1～5、7、7b、8、9 皆 PASS）。

## Reply

**不需修：** PostToolUse 未實作屬已登錄的 SA-346（Blocked，REQ-309 批次 1），D-201 已對不支援事件發出警告；D-183 的驗收範圍超出其修正目標，範圍文字交 PM 修訂。
- 未實跑：本次以程式碼與 backlog 核對，未執行 cargo 或驗收腳本。
