# REQ-280：`/security-review` 分支資安審查

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/security-review` 審查目前分支相對 origin 預設分支的 diff，找出注入、認證、資料外洩等資安風險。需要 `origin` remote。

## Claude Code 行為（來源）
- 官方 Commands 文件：「Analyze the changes on your current branch for security vulnerabilities. Reviews the diff between your branch and origin's default branch, identifying risks like injection, auth issues, and data exposure. Needs an `origin` remote; if the review fails with an `ambiguous argument` error, see the error reference」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為開發者，我希望在開 PR 前對分支變更做一次資安專項審查，及早發現注入、認證與資料外洩風險。

## 功能需求 (FR)
FR-280-01：系統必須註冊 `/security-review` 斜線命令。
FR-280-02：審查範圍為目前分支相對 `origin` 預設分支（`origin/HEAD`）的 diff。
FR-280-03：回報資安 findings：每筆含檔案:行號、風險類別（注入、認證／授權、資料外洩等）、說明與建議修法；無風險時明確說明未發現資安問題。
FR-280-04：沒有 `origin` remote 或無法解析 `origin/HEAD` 時，明確報錯並說明修正方式（如 `git remote set-head origin -a`），不得改審其他範圍。

## 非功能需求 (NFR)
NFR-280-01：審查只讀取本機 git 物件與工作樹，不上傳程式碼到第三方服務（模型呼叫除外）。
NFR-280-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-280-01：測試 repo 分支引入字串拼接 SQL，執行 `/security-review`，findings 含該檔案:行號與注入類別。
AC-280-02：無 `origin` remote 的 repo 執行，輸出明確錯誤與修正建議。
AC-280-03：分支無資安問題時，輸出未發現資安問題。

## 相依
- REQ-276-code-review-command（findings 呈現格式共用）
- REQ-003-slash-commands（斜線命令分派）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-276[REQ-276-code-review-command] --> REQ-280[REQ-280 /security-review 分支資安審查]
    REQ-003[REQ-003-slash-commands] --> REQ-280[REQ-280 /security-review 分支資安審查]
```

## 開放問題（待裁決）
- OQ-1：findings 格式是否直接沿用 REQ-276（編號清單＋標籤），建議沿用，由 lead 裁決。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。
