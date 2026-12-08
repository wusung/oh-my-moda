**Task ID:** SA-060-swe-ommd-verify-fail
**From:** triage（wD:pF8）
**To:** swe-N
**Assignee:** swe-1172 (or next available swe-N)
**Background:** ommd 遇到 UTF-8 編碼錯誤：Grep(SA-207) 返回 'stream did not contain valid UTF-8' 以及 Regex parse error in ommd internal grep command：regex parse error: unclosed counted repetition for pattern 'Ultrareview {'。此錯誤發生在 swe-ommd 執行 SA-060-swe-ommd（Ultrareview 實作）任務期間，顯示 ommd 內部 grep 命令的正則表達式解析失敗。
**Scope:** 修正 ommd 內部 grep 命令的正則表達式，使其正確處理 'Ultrareview {' 這種模式，避免未閉合的計數重複錯誤。
**Acceptance Criteria:** 
1. cargo check --workspace 通過
2. 已 commit 所有變更
3. 已寫 handoff/SA-060-swe-ommd-verify-fail-merge-platform.md
4. ommd 內部 grep 命令不再產生 regex parse error 處理 'Ultrareview {' 模式
**分類：** 實作缺陷
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs（或相關 grep 實作檔案）
2. Edit 相關檔案：修正正則表達式以正確處理計數重複（如 {n,} 或 {n,m}）
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo check --workspace 2>&1 | tail -20，貼真實輸出
4. Edit 同檔：commit 所有變更（訊息含 Task ID）
5. Write /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-verify-fail-merge-platform.md（Task ID、分支、worktree、交接單路徑、check 輸出、git log、驗收條件）
**Notes:** 不要載入任何 skill；不送 coordinator。