**Task ID:** D-391
**PR:** #1196 https://github.com/wusung/oh-my-moda/pull/1196
**分支：** D-391-swe-20262825
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-391-swe-20262825
**Head：** c9dea4634988dc382b49fa8e2ba9dfe3c8a7ab16
**標題：** Bash 前景 timeout 以毫秒生效（預設 120s）、description 顯示於執行與詢問畫面
**開立：** task_pr.py 2027-01-01 08:38:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-391
分支: D-391-swe-20262825
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-391-swe-20262825
派工單: handoff/D-391-swe-20262839.md
git log --oneline main..HEAD:
c9dea46349 D-391: 修正 d225 bash shell 說明測試，扣除固定時限文字 120000 ms
865b20b761 D-391: Bash 前景 timeout 以 ms 生效、預設 120s、description 顯示於執行與詢問畫面

本次修正與原因：
CI FAIL（run 53058197254）單一項 d225_bash_shell::ac13_the_description_names_bash_and_never_changes。AC-250-04-01 規定前景時限預設 120000 ms，about.rs 已改為 120000 ms；d225 測試斷言仍扣除舊文字 (30 seconds by default)，殘留數字使「不含數字」斷言失敗，屬測試期待過舊，非產品缺陷。改測試扣除 (120000 ms by default)，產品碼不變；d225 說明測試於 run 53063026213 QUICK PASS（1 passed）。

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d225_bash_shell.rs：ac13 斷言扣除的固定時限文字由 (30 seconds by default) 改為 (120000 ms by default)，對應 about.rs 預設 120000 ms。
- docs/notes/swe/D-391.md：補 2027-01-01 swe-20262839 開發筆記（結果、根因、教訓）。

驗收條件：
- AC-250-04-01：前景 timeout（ms）生效；預設 120000 ms；上限 600000 ms；OMMD_BASH_TIMEOUT_SECS 保留；逾時未停用時移入背景、CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1 時終止。（先前已通過，本次未變）
- AC-250-04-03：description 出現在執行與權限詢問畫面。（先前已通過，本次未變）

不含 handoff/；未改 backlog／changelog；未合併 PR；無 amend／rebase／force push。

**已合入：** PR #1196 4b701dd58fee1128f965ede2443f892d97fb22d5（pr_merge.py）
