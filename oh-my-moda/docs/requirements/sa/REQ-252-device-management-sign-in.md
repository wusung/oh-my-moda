# REQ-252：裝置管理登入（company sign-in via device management）

**狀態：** 草案（2026-12-15，SA）

## 功能描述
支援透過裝置管理的公司登入：在 managed settings 設定 `inferenceIdpOidc` 與 `ANTHROPIC_BASE_URL`，使用者即可透過身分提供者（IdP）登入，無需 `apiKeyHelper` 指令碼。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added company sign-in through device management: set `inferenceIdpOidc` and `ANTHROPIC_BASE_URL` in managed settings, and people sign in through your identity provider with no `apiKeyHelper` script」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為企業使用者，我希望能透過公司身分提供者登入 ommd，無需 `apiKeyHelper` 指令碼，以符合公司身分管理政策。

## 功能需求 (FR)
FR-252-01：系統必須支援在 managed settings 中設定 `inferenceIdpOidc` 與 `ANTHROPIC_BASE_URL`。
FR-252-02：系統必須允許使用者透過身分提供者（IdP）進行公司登入。
FR-252-03：公司登入流程不得依賴 `apiKeyHelper` 指令碼。

## 非功能需求 (NFR)
NFR-252-01：登入流程必須與既有認證流程（API Key、OAuth）並存。
NFR-252-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-252-01：設定 `inferenceIdpOidc` 與 `ANTHROPIC_BASE_URL` 後，應能透過 IdP 進行公司登入。
AC-252-02：公司登入不得要求 `apiKeyHelper` 指令碼。

## 相依
- REQ-064 認證方式（SSO / 組織登入）
- REQ-251 跨帳號／組織繼續提示

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-064[REQ-064 認證方式] --> REQ-252[REQ-252 裝置管理登入]
    REQ-252 --> REQ-251[REQ-251 跨帳號／組織繼續提示]
```

## 開放問題（待裁決）
- OQ-1：ommd 的 managed settings 結構是否已準備好承載 `inferenceIdpOidc`？

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義裝置管理登入需求。