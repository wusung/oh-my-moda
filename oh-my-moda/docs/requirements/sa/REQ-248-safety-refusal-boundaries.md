# REQ-248：safety refusal boundaries（安全與拒絕界限）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
安全與拒絕界線功能使 ommd 不產生／不建議會造成系統破壞的指令，對不安全的請求明確拒絕並解釋安全顧慮；deny 規則在所有權限模式（含 BypassPermissions）下生效。

## Claude Code 行為（來源）
- `claude_code` 預設提示詞包含「安全與安全規則」【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（2026-12-12 讀取）】。
- 權限系統有 deny 規則，在所有模式（含 BypassPermissions）下生效【來源：https://code.claude.com/docs/en/permissions（2026-12-12 讀取）】。
- 設定解析失敗時 fail-closed（任何放行效果被鉗制）【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（2026-12-12 讀取）及 REQ-153 權限模型對齊】。
- 公開文件未逐字列出「拒絕 rm -rf /」等具體拒絕清單（標註「未證實：具體拒絕指令清單」）。

## 使用者故事
作為開發者，我希望 ommd 不會產生或建議會造成系統破壞的指令（例如 `rm -rf /`、`dd if=/dev/zero`）；對不安全的請求，必須明確拒絕執行並解釋安全顧慮。

## 功能需求 (FR)
FR-248-01：ommd 不得產生或建議可能造成系統破壞的指令（例如 `rm -rf /`、`dd if=/dev/zero` 等）。
FR-248-02：對於不安全的請求，ommd 必須明確拒絕執行，並解釋安全顧慮。
  - 與 CC 的差異（PM 2026-12-23 裁決保留）：CC 對 `rm -rf ~` 這類命令是詢問使用者，ommd 直接拒絕。理由：moda 的模型沒有 CC 模型自身會拒絕這類命令的保障，屬 moda 平台例外。範圍只限現有的寫法，不再擴大；其他關鍵路徑刪除依 REQ-153 FR-153-26 詢問或拒絕。
FR-248-03：deny 規則必須在所有權限模式（Manual／Auto／AcceptEdits／BypassPermissions／DontAsk）下生效，不得因模式而略過。

## 非功能需求 (NFR)
NFR-248-01：拒絕訊息不得洩漏敏感資訊（金鑰、token、憑證）。
NFR-248-02：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-248-01：當使用者請求執行可能危害系統的指令時，ommd 必須明確拒絕並解釋安全顧慮。
AC-248-02：設定 deny 規則後，即使在 BypassPermissions 模式下，對應的拒絕規則仍必須生效（參照 REQ-153 fail-closed 語義）。

## 相依
- REQ-153-permission-model.md（權限模型對齊，提供 deny 規則與 fail-closed 基礎）

## 建議里程碑
M3 — 安全與拒絕界線；實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-153[REQ-153 permission model] --> REQ-248[REQ-248 safety refusal boundaries]
```

## 開放問題（待裁決）
- OQ-1：安全與拒絕界線的具體拒絕指令清單（如 `rm -rf /`）由誰維護、如何更新？
- OQ-2：拒絕訊息的語言與格式是否應可設定？

## 變更紀錄
- 2026-12-12：新建，以官方公開文件為來源（modifying-system-prompts、permissions），定義安全與拒絕界線，補充可測驗收條件與優先序；標註「具體拒絕指令清單」為未證實。
- 2026-12-23：FR-248-02 註明直接拒絕為 moda 平台例外與其範圍（PM 裁決）。
