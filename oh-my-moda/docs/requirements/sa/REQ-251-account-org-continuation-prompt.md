# REQ-251：VS Code 與背景會話跨帳號／組織繼續提示

**狀態：** 草案（2026-12-15，SA）

## 功能描述
在 VS Code 與背景會話中，當對話要繼續於與啟動時不同的帳號或組織時，系統會先顯示提示（rolling out）。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added a prompt in VS Code and background sessions before a conversation continues on a different account or organization than it started on (rolling out)」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為在 VS Code 或背景會話中工作的使用者，我希望在對話將繼續於不同帳號或組織時先收到提示，以確認帳號切換是意料之內。

## 功能需求 (FR)
FR-251-01：系統必須在 VS Code 會話中偵測對話繼續目標帳號／組織與啟動時不同的情況。
FR-251-02：系統必須在背景會話中偵測對話繼續目標帳號／組織與啟動時不同的情況。
FR-251-03：偵測到跨帳號／組織繼續時，必須在繼續前顯示提示並等待使用者確認。
FR-251-04：提示必須說明原始帳號／組織與目標帳號／組織。

## 非功能需求 (NFR)
NFR-251-01：提示不得阻塞非跨帳號情況的會話繼續。
NFR-251-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-251-01：VS Code 會話跨帳號／組織繼續前，應顯示確認提示。
AC-251-02：背景會話跨帳號／組織繼續前，應顯示確認提示。

## 相依
- REQ-064 認證方式（SSO / 組織登入）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-064[REQ-064 認證方式] --> REQ-251[REQ-251 跨帳號／組織繼續提示]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有多組織帳號切換機制，由誰定義？

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 VS Code 與背景會話跨帳號／組織繼續提示需求。