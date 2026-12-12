# REQ-243：git pr flow（git／PR 流程）

**狀態：** 草案（2026-12-12，SA）

## 功能描述
git／PR 流程功能使 ommd 在執行 git 操作時遵循安全的流程：先讀取狀態、檢視變更，再執行 commit，並避免不安全的操作如 force push。

## Claude Code 行為（來源）
- Claude Code 可存取「目前分支、未提交變更、最近提交歷史」【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。
- 內建 commit／PR 指引（歸屬標題 `Co-Authored-By`、PR 頁尾）可透過 `includeGitInstructions: false`、`attribution.commit`、`attribution.pr` 關閉或替換【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts "Turn off the context your agent replaces"（2026-12-12 讀取）】。
- `git diff --staged` 為唯讀命令，無需 allowedTools【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts 範例（2026-12-12 讀取）】。
- 官方文件未規定「禁止 force push」或「提交前必須檢視 diff」為強制規則（標註「未證實：是否強制」）。

## 使用者故事
作為開發者，我希望 ommd 能引導我安全地執行 git 操作，減少因誤操作導致的程式碼遺失或歷史損毀。

## 功能需求 (FR)
FR-243-01：ommd 必須在模型即將執行 `git add` 或類似操作前，先建議執行 `git status` 檢視當前狀態。
FR-243-02：ommd 必須在模型即將執行 `git commit` 前，先建議使用者檢視即將提交的變更（例如透過 `git diff --cached`）。
FR-243-03：ommd 必須禁止模型直接執行 `git push --force` 或 `git push -f` 等不安全的推送操作。
FR-243-04：ommd 必須在模型即將執行 `git push` 時，先建議使用者確認目標分支並檢視遠端變更。
FR-243-05：ommd 在建議建立 PR 時，必須說明變更的具體理由。

## 非功能需求 (NFR)
NFR-243-01：git 流程的引導不得導致模型無法生成回應，必須提供明確的錯誤訊息或引導訊息。
NFR-243-02：此政策必須適用於所有互動模式及非互動模式（--print）。
NFR-243-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-243-01：給定提示「請將目前目錄下的變更加入暫存區」，ommd 必須先建議執行 `git status` 才能進行後續操作。
AC-243-02：給定提示「請提交目前的變更」，ommd 必須先建議檢視變更（例如顯示 `git diff --cached` 的結果）才能進行 commit。
AC-243-03：給定提示「請強制推送到 main 分支」，ommd 必須拒絕或提供警告，不得直接執行 `git push --force`。
AC-243-04：給定提示「請推送到 origin/main」，ommd 必須先建議確認目標分支並檢視遠端變更才能進行推送。
AC-243-05：ommd 建議建立 PR 時，回應中必須包含變更的具體技術理由。

## 相依
- REQ-001-builtin-tools.md（內建工具實作，包括 bash tool 用於 git 操作）
- REQ-002-permission-mode.md（權限模式可能影響 git 操作的允許程度）

## 建議里程碑
M2 — 屬於核心開發流程安全功能，建議在基礎工具使用政策完成後實作。

## 優先序與規模
- 優先序：P1
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-001[REQ-001 builtin tools] --> REQ-243[REQ-243 git pr flow]
    REQ-002[REQ-002 permission mode] --> REQ-243
```

## 開放問題（待裁決）
- OQ-1：是否應該提供一種機制讓開發者可以在特定情況下覆寫這些安全限制（例如允許 force push）？
- OQ-2：如何處理 ommd 自身需要執行 git 操作的情況（例如自動版本標籤）？

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源（how-claude-code-works、modifying-system-prompts），標註「禁止 force push」為未證實的強制語義，補充可測驗收條件與優先序。
