# REQ-283：`ommd rm` 安全移除背景會話（未推送 commit 防護、`--discard-unpushed`、`--force-remove-worktree`）

**狀態：** 採用（PM 2026-12-20，backlog SA-301，P2）

## 功能描述
`ommd rm <id>` 移除背景會話並刪除其 worktree 前，必須判定「是否安全」。worktree 有未推送的 commit 或未提交變更時拒絕刪除，並回報一個可回傳的確認值；使用者以 `--discard-unpushed <commit>@<worktree-id>` 明確放棄，或在 hook／git 刪不掉 worktree 目錄時以 `--force-remove-worktree <worktree-id>` 強制刪除。REQ-062 只寫到「僅在安全時移除」，沒有定義安全條件與這兩個選項（REQ-062 開放問題「rm 的安全判定條件為何」由本 REQ 回答）。

## Claude Code 行為（來源）
`claude rm --help`（本機 Claude Code 2.1.353，2026-12-20 實跑）：

```
Usage: claude rm <id> [--discard-unpushed <commit>@<worktree-id>] [--force-remove-worktree <worktree-id>]

  If it's safe, remove a background session from the list and delete its worktree. Its conversation is kept: `claude --resume` lists it. Unlike `stop`, works on already-exited sessions.
  --discard-unpushed <commit>@<worktree-id>  also discard the worktree's unpushed commits (and any uncommitted changes) while it is still the same worktree at that commit — pass the value a previous 'claude rm <id>' reported
  --force-remove-worktree <worktree-id>      delete the worktree directory even though the WorktreeRemove hook or git couldn't remove it (its repository must list it as a worktree, or have dropped it in a removal that couldn't delete it; no uncommitted changes to tracked files, submodules included; the branch is kept) — pass the value a previous 'claude rm <id>' reported
```

來源屬 changelog 比對以外的官方文件缺口巡檢（`claude <子命令> --help` 選項逐一比對 REQ 全文，這兩個選項無任何 REQ 提及）。

## 使用者故事
作為用背景會話平行開發的工程師，我希望清理會話時不會誤刪還沒推送的 commit；確定不要時，能用上一次 `rm` 回報的值明確放棄，而不是用一個籠統的 `--force`。

## 功能需求 (FR)
- FR-283-01：`ommd rm <id>` 在刪除 worktree 前檢查：(a) 相對 upstream（無 upstream 時相對建立會話時的 base）有未推送 commit；(b) 有未提交變更（含 submodule）。任一成立即不刪除 worktree、不移除會話條目，非零結束。
- FR-283-02：FR-283-01 拒絕時，輸出原因與可回傳的值 `<commit>@<worktree-id>`（`<commit>` 為 worktree 目前 HEAD 的 commit），並提示以 `--discard-unpushed <該值>` 重跑。
- FR-283-03：`--discard-unpushed <commit>@<worktree-id>` 只在 worktree 仍是同一個 worktree 且 HEAD 仍為該 commit 時生效：丟棄未推送 commit 與未提交變更，刪除 worktree 並移除會話條目。值不符（HEAD 已前進、worktree id 不同）時拒絕並重新回報新值，不得刪除。
- FR-283-04：WorktreeRemove hook 或 `git worktree remove` 刪不掉目錄時，輸出原因與 `<worktree-id>`，提示以 `--force-remove-worktree <worktree-id>` 重跑；會話條目不移除。
- FR-283-05：`--force-remove-worktree <worktree-id>` 只在以下條件全成立時刪除目錄：該 repo 仍列出此 worktree（或先前移除時已自清單除名但目錄刪不掉）；tracked 檔案（含 submodule）無未提交變更。分支保留，不刪除。條件不符時拒絕並說明。
- FR-283-06：成功移除後，會話對話紀錄保留，`ommd --resume` 仍可列出；`ommd agents` 不再列出該會話。對已結束的會話同樣可用（與 `stop` 區別）。
- FR-283-07：兩個選項的值必須與 `<id>` 對應的會話相符；誤用他會話的值時拒絕。

## 非功能需求 (NFR)
- NFR-283-01：任何拒絕路徑不得改動 worktree、分支或會話條目（只讀檢查）。
- NFR-283-02：模組化：放 `cli/src/commands/rm.rs`（或 REQ-062 既有檔），安全判定邏輯放 library crate；`cargo test --workspace` 全綠。

## 驗收條件（可測試）
- AC-283-01：建立背景會話，在其 worktree 提交 1 個未推送 commit；`ommd rm <id>` 非零結束，輸出含 `<commit>@<worktree-id>`，worktree 目錄與 commit 仍在，`ommd agents` 仍列出該會話。
- AC-283-02：以 AC-283-01 回報值執行 `ommd rm <id> --discard-unpushed <值>`：worktree 刪除、會話不再列於 `ommd agents`、`ommd --resume` 仍列出其對話；分支上的未推送 commit 不再存在於 worktree。
- AC-283-03：AC-283-01 之後在 worktree 再提交 1 個 commit，用舊值執行 `--discard-unpushed`：拒絕、非零結束、輸出新值，worktree 未刪。
- AC-283-04：worktree 只有未提交變更（無新 commit）時，`ommd rm <id>` 同樣拒絕並回報值。
- AC-283-05：以會失敗的 WorktreeRemove hook（exit 1）模擬刪除失敗：`ommd rm <id>` 輸出 `<worktree-id>` 並提示 `--force-remove-worktree`；以該值重跑後目錄刪除、分支仍存在。
- AC-283-06：AC-283-05 情境下 tracked 檔案有未提交變更時，`--force-remove-worktree` 拒絕，目錄保留。
- AC-283-07：乾淨且已推送的會話，`ommd rm <id>` 直接成功、結束碼 0。

## 相依
- REQ-062（背景會話子命令；本 REQ 細化其 FR-062-05／NFR-062-02 與開放問題「rm 安全判定」）。
- WorktreeRemove hook（hooks 事件，既有 hooks REQ）。

## 建議里程碑
M2：與 REQ-062 同批。

## 優先序與規模
P2／M。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  REQ-062[REQ-062 背景會話子命令] --> REQ-283[REQ-283 rm 安全移除]
  HOOK[WorktreeRemove hook] --> REQ-283
```

## 開放問題（待裁決）
- OQ-1（已裁決，PM 2026-12-20）：本 REQ 為 rm 安全條件正本；REQ-062 FR-062-05 引用本 REQ，不併回。
- OQ-2（交 Lead，PM 2026-12-20）：無 upstream 時「未推送」的比較基準（建立會話時的 base commit 或預設分支）。
  - **Lead 裁決（2026-12-20）：** 依序取第一個可得者：(1) 建立會話時記錄的 base commit（會話建立時必須寫入會話紀錄）；(2) 無紀錄（舊會話）時，取與 repo 預設分支（`origin/HEAD` 指向的分支，無則本機 `main`、再無則 `master`）的 merge-base；(3) 兩者都無法判定時視為「有未推送 commit」，拒絕刪除並回報 `<commit>@<worktree-id>`（fail-closed）。理由：base commit 精確界定該會話自己產生的 commit，以預設分支為基準會把從其他功能分支開出的會話誤判；無法判定時寧可要使用者以 `--discard-unpushed` 明確放棄，也不靜默刪除使用者的工作。拒絕訊息須註明採用的基準（base／merge-base／無法判定）。

## 變更紀錄
- 2026-12-20：初版（官方文件缺口巡檢，cc-changelog UPTODATE v2.1.353）。
- 2026-12-20：PM 採用為 SA-301（18029444a）；OQ-1 已裁決，OQ-2 交 Lead。
