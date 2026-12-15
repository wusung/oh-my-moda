**Task ID:** SA-214
**PR:** #176 https://github.com/wusung/oh-my-moda/pull/176
**分支：** SA-214-swe-20261422
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215
**Head：** 9a9bd3bfc947645f41b8628f623f4b3a5a73326b
**標題：** SA-214: 同步 backlog 與驗收材料至 main 狀態
**開立：** task_pr.py 2026-12-15 15:19:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-swe-20261422
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215/handoff/SA-214-swe-20261429.md
驗收退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-verify-fail.md
PR 紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-merge-platform.md

本次修正與原因：
- 與 main 合併（git merge main，不 rebase/force），解 handoff/SA-214-merge-platform.md 與 handoff/RELEASE-PLAN-v0.7.0-pm.md 兩檔衝突（commit 9a9bd3bf）。
- docs/notes/swe/SA-214.md：補 2026-12-15 swe-20261430 筆記（結果／根因／教訓，引用 SA-214-verify-fail.md 退回項目）。
- crates/ 無程式碼異動：git diff main -- crates/ 為空；verify-fail 列舉的四項程式缺陷（hook 舊簽名呼叫 run_pre_tool_use/run_stop、slug 斷言期望值、Agent::run 空路徑注入、Scratchpad::new Windows 分支＋AC-197-10 報告）均已與 main 同步，故本次僅補筆記並重推，不改程式碼。
- PR #172 merge-guard 已於 fee6086f 消除：新驗收腳本改寫為 scripts/py/Python，tests/acceptance/*.sh 已移除；PR 說明標註「純文件：是」。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆通過（CI 仍為最終判定）。

git log --oneline main..HEAD:
9a9bd3bf SA-214: 與 main 合併並解 handoff 兩檔衝突，補 swe-20261430 筆記
6680aeda SA-214: 確認 worktree crates/ 與 main 同一、無程式碼異動；補 swe-20261429 筆記
c62c32db SA-214: 同步 PR 紀錄 head 與已推送的 4a631609
4a631609 SA-214: 合併 main 解決 PR #176 與 main 衝突，修正 handoff 三檔衝突記錄
fee6086f SA-214: 純文件任務標註＋驗收腳本 .sh 改寫為 Python（消除 bash_lint new-file）

驗收條件：merge-guard（bash_lint、crates/ 程式碼、純文件標註通過）、CI lint、review 通過；PR 紀錄 handoff/SA-214-merge-platform.md 由 task_pr.py 寫入；不合併、不直接執行 gh，推進器後續處理。

**純文件：** 是
