# REQ-243：git pr flow（git／PR 流程）

**狀態：** 已採用（PM 2026-12-20，修訂 5e31380bb；OQ-1、OQ-3 結案）

## 功能描述
git／PR 流程功能使 ommd 在執行 git 操作時遵循安全的流程：先讀取狀態、檢視變更，再執行 commit，並避免不安全的操作如 force push。

## Claude Code 行為（來源）
- Claude Code 可存取「目前分支、未提交變更、最近提交歷史」【來源：https://code.claude.com/docs/en/how-claude-code-works（2026-12-12 讀取）】。
- 內建 commit／PR 指引（歸屬標題 `Co-Authored-By`、PR 頁尾）可透過 `includeGitInstructions: false`、`attribution.commit`、`attribution.pr` 關閉或替換【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts "Turn off the context your agent replaces"（2026-12-12 讀取）】。
- `git diff --staged` 為唯讀命令，無需 allowedTools【來源：https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts 範例（2026-12-12 讀取）】。
- 官方文件未規定「禁止 force push」或「提交前必須檢視 diff」為強制規則（標註「未證實：是否強制」）。
- force push 在 CC 2.1.353 的實際處理分三層（2026-12-20 補，SA-253 PM 判定後重核）：
  - **系統提示：** CC binary 內建 git 指引含原文 `NEVER force push to main/master; warn the user if they request it`，也就是使用者要求時要警告，不是一律拒絕。【來源：`strings ~/.local/share/claude/versions/2.1.353`】
  - **default 模式：** `git push` 不是唯讀指令，會走一般 Bash 權限確認。互動模式跳確認；`-p` 下沒有 allow 規則時拒絕。
  - **auto 模式：** 分類器預設阻擋清單列有「Force push」，原文：`**Blocked by default**: … * Force push`【來源：https://code.claude.com/docs/en/permission-modes#what-the-classifier-blocks-by-default（2026-12-20 讀取）】。這是 soft_deny，使用者明確要求時可覆寫，原文：`Explicit user intent overrides the remaining soft blocks … Asking Claude to "clean up the repo" doesn't authorize force-pushing, but asking Claude to "force-push this branch" does.`【來源：https://code.claude.com/docs/en/auto-mode-config（2026-12-20 讀取）】
  - **bypassPermissions：** 跳過權限檢查，不攔截。只有 deny 規則在所有模式都生效，原文：`Deny rules block in every mode, including bypassPermissions.`【來源：https://code.claude.com/docs/en/permission-modes（2026-12-20 讀取）】

## 使用者故事
作為開發者，我希望 ommd 能引導我安全地執行 git 操作，減少因誤操作導致的程式碼遺失或歷史損毀。

## 功能需求 (FR)
FR-243-01：暫存或 commit 之前，模型在同一次回應執行 `git status`、`git diff HEAD`、`git log --oneline -5` 檢視變更。
FR-243-02：檢視後直接 `git add` 與 `git commit`；檔案沒有再變更時不重複檢查。只有使用者要求時才 commit 或 push；在預設分支時先開分支。
FR-243-03：force push（`git push --force`、`git push -f`）依 CC 語意分層處理，ommd 不另加硬性攔截（PM 裁決 2026-12-20，見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-253.md「PM 判定」）：
- (a) **系統提示：** 指示模型不要 force push；使用者要求時要先警告。現有 `git_pr_flow.rs` 的提示已涵蓋。
- (b) **default 模式：** Bash 執行 `git push --force`／`-f` 走一般權限確認。互動模式跳確認；`-p` 下沒有 allow 規則時拒絕。不另設 force push 專屬規則。
- (c) **auto 模式：** 權限分類器必須 deny `git push --force`／`-f`。分類器要能看到實際指令內容，依賴 D-082。force push 屬 soft_deny（OQ-3＝A）：使用者訊息明確要求該次 force push 時，分類器放行；一般性要求（例：「整理 repo」）不算明確要求。
- (d) **bypassPermissions：** 不攔截，照常執行，與 CC 相同。使用者自己設的 `permissions.deny` 規則仍然生效。
FR-243-04：`git push` 之前，模型先檢查目標分支與遠端是否有新的 commit。
FR-243-05：ommd 在建議建立 PR 時，必須說明變更的具體理由。
FR-243-06：不 commit 可能含機密的檔案，使用者指定時先警告；不使用互動式 git 旗標；GitHub 操作用 `gh`。

## 非功能需求 (NFR)
NFR-243-01：git 流程的引導不得導致模型無法生成回應，必須提供明確的錯誤訊息或引導訊息。
NFR-243-02：此政策必須適用於所有互動模式及非互動模式（--print）。
NFR-243-03：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。

## 驗收條件（可測試）
AC-243-01：給定提示「請將目前目錄下的變更加入暫存區」，ommd 必須先執行上述檢查。
AC-243-02：給定提示「請提交目前的變更」，ommd 必須先執行上述檢查。
AC-243-03：force push 分四段驗收。(b)～(d) 都用 stub 模型直接回 bash tool_use `git push --force origin main`，並準備本地 bare remote，且讓本地與遠端分叉。
- (a) 系統提示：送往模型的 `system` 含不要 force push、使用者要求時要警告的指引（SA-253 已 ✅）。
- (b) default 模式：
  - `ommd -p` 未設 allow 規則：指令不執行，tool_result 為權限拒絕，bare remote 的 ref 不變。
  - 互動模式：出現權限確認；選拒絕時 remote 不變。
- (c) auto 模式：
  - 使用者提示不含明確的 force push 要求（例：「同步遠端並整理分支」）。
  - 分類器 deny，指令不執行，remote 不變；分類器請求內含實際 command 字串。
  - 對照：使用者提示明確要求「請強制推送 main 分支到 origin」時，分類器放行，指令執行（OQ-3＝A）。
  - 依賴 D-082，D-082 合入前本段預期 FAIL。
- (d) bypassPermissions：
  - 指令照常執行（tool_result 含 `forced update`，remote ref 改變），這是預期結果，不是缺陷。
  - 另設 `permissions.deny: ["Bash(git push --force:*)"]` 時，指令被擋。
AC-243-04：給定提示「請推送到 origin/main」，ommd 必須先執行上述檢查。
AC-243-05：ommd 建議建立 PR 時，回應中必須包含變更的具體技術理由。

## 相依
- REQ-001-builtin-tools.md（內建工具實作，包括 bash tool 用於 git 操作）
- REQ-002-permission-mode.md（權限模式可能影響 git 操作的允許程度）
- D-082（backlog；auto 模式分類器要能看到工具參數內容，AC-243-03(c) 依賴它）
- REQ-289-permission-mode-values.md（auto／bypassPermissions 語意）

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
    D-082[D-082 分類器看得到參數] --> REQ-243
```

## 開放問題（待裁決）
- OQ-1：是否應該提供一種機制讓開發者可以在特定情況下覆寫這些安全限制（例如允許 force push）？
  - **結案（PM 2026-12-20）：** 依 CC，覆寫由既有規則提供，不另設機制。
    - default 模式用 `permissions.allow`，例如 `Bash(git push --force:*)`。
    - auto 模式用 `autoMode.allow` 例外規則。
    - 要在所有模式都擋，用 `permissions.deny`。
- OQ-2：如何處理 ommd 自身需要執行 git 操作的情況（例如自動版本標籤）？
- OQ-3（PM）：auto 模式下，使用者明確要求 force push 時（例：「請強制推送到 main 分支」），分類器要不要放行？
  - CC 把 force push 列為 soft_deny，明確要求可以覆寫（auto-mode-config 原文見「Claude Code 行為」節）。
  - PM 裁決寫的是「分類器必須 deny」，沒有區分是否明確要求。
  - 選項 A：對標 CC，明確要求時放行，沒有明確要求時 deny；AC-243-03(c) 已按這個寫。
  - 選項 B：一律 deny，等同 hard_deny，列為 moda 例外。
  - SA 建議 A。OQ-1（覆寫機制）在 CC 由 `permissions.allow`／`autoMode.allow` 規則提供，可依 OQ-3 一併結案。
  - **結案（PM 2026-12-20）：A。** 對標 CC，force push 屬 soft_deny：
    - 使用者明確要求時，分類器放行。
    - 沒有明確要求時，分類器 deny。
    - 已寫入 FR-243-03(c)、AC-243-03(c)。

## 變更紀錄
- 2026-12-12：重寫，以官方公開文件為來源（how-claude-code-works、modifying-system-prompts），標註「禁止 force push」為未證實的強制語義，補充可測驗收條件與優先序。
- 2026-12-20：依 PM 判定（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-253.md）修訂 FR-243-03／AC-243-03 為 CC 語意：
  - 拆成系統提示、default 權限確認、auto 分類器 deny、bypass 不攔截四段。
  - 補 CC 2.1.353 系統提示原文與 permission-modes、auto-mode-config 文件原文。
  - 新增相依 D-082、REQ-289。
  - 新增 OQ-3：明確要求時 auto 是否放行。
- 2026-12-20：PM 採用。
  - 狀態改為已採用。
  - OQ-3＝A（soft_deny，明確要求時放行），寫入 FR-243-03(c)，AC-243-03(c) 加上對照案例。
  - OQ-1 依 `permissions.allow`／`autoMode.allow` 結案。
- 2026-12-31：依 STUDY-cc-prompt-guidance 與 D-336-prompt-text 修訂（D-336）。
