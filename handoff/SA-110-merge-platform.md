**Task ID:** SA-110
**PR:** #365 https://github.com/wusung/oh-my-moda/pull/365
**分支：** SA-110-swe-20261789
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261789
**Head：** d857025aa709e9e69418c4225556a55422f90080
**標題：** /goal 自動回合迴圈、卡死保護、錯誤分類、check-in 與 hooks 閘（REQ-091）
**開立：** task_pr.py 2026-12-19 10:55:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-110: 重推 /goal 自動回合迴圈、卡死保護、錯誤分類、check-in 與 hooks 閘（REQ-091）

Task ID：SA-110
分支：SA-110-swe-20261789
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261789
交接單：handoff/SA-110-swe-20261792.md

本次修正與原因：
PR #337 先後被 CI lint（job=lint；interactive.rs 單檔超 800 行上限）與 review agent 退回，分類為實作缺陷（詳 handoff/SA-110-verify-fail.md）：`handle_input_line` 僅傳入本輪 `&input`，不含過往對話歷史與本輪助手輸出 `answer`（FR-091-02）；`set_goal` 超過 4,000 字元條件誤判為 `Empty` 並印「Goal condition must not be empty.」（FR-091-01）。HEAD e286afb40 已將評估驅動拆往 `interactive/goal_loop.rs`（條件＋完整對話送評估器）、`set_goal` 回傳 `TooLong` 並印「Goal condition too long (max 4000 characters)」、interactive.rs 壓至 710 行。本輪（swe-20261792）僅補寫修正筆記，無額外程式碼變更。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261789 log --oneline main..HEAD：
d857025aa SA-110: swe-20261792 補寫修正筆記並重推；本地重驗 check/test/lint 全通過
e286afb40 SA-110: /goal 補齊自動回合迴圈、卡死保護、錯誤分類、check-in 與 hooks 閘（REQ-091）

驗收條件：cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast 通過（goal:: 22/22，0 失敗）；module_lint.py MODULE-LINT OK 294；與 main 合併乾淨無衝突。本機已全數驗證通過（CI 仍為最終判定）。

只修本任務的問題；未實作退回檔註明「屬其他任務」的條件（無）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #365 3ab4bdbd164199134556444adfa80d4b00b6ca2e（pr_merge.py）
