# REQ-253：Enterprise Admin Console 登入到期警告

**狀態：** 草案（2026-12-15，SA）

## 功能描述
在 Enterprise Admin Console 登入到期前 7 天內顯示警告：於啟動時顯示、在 `claude -p` 的 stderr 輸出，並在 `claude auth status` 中以日期形式顯示。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added a warning in the last 7 days before an Enterprise Admin Console sign-in expires: at startup, on stderr in `claude -p`, and as a date in `claude auth status`」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為企業使用者，我希望在登入到期前 7 天收到警告，以便及時更新憑證，避免登入失效。

## 功能需求 (FR)
FR-253-01：系統必須在 Enterprise Admin Console 登入剩餘不到 7 天時顯示警告。
FR-253-02：警告必須在啟動時顯示。
FR-253-03：警告必須在 `claude -p` 的 stderr 輸出中顯示。
FR-253-04：`claude auth status` 必須以日期形式顯示到期日。

## 非功能需求 (NFR)
NFR-253-01：警告不得在登入未接近到期時顯示。
NFR-253-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-253-01：登入剩餘不到 7 天時，啟動應顯示到期警告。
AC-253-02：`claude -p` 的 stderr 應包含到期警告。
AC-253-03：`claude auth status` 應顯示到期日期。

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
    REQ-064[REQ-064 認證方式] --> REQ-253[REQ-253 Enterprise 登入到期警告]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 Enterprise Admin Console 整合與登入到期日追蹤？

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 Enterprise Admin Console 登入到期警告需求。