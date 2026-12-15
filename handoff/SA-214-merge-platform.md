**Task ID:** SA-214
**PR:** #176 https://github.com/wusung/oh-my-moda/pull/176
**分支：** SA-214-swe-20261422
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215
**Head：** 4a631609cfa3f93832284bf49aaa598dc26c7649
**標題：** SA-214: 純文件任務標註＋驗收腳本 .sh 改寫為 Python（消除 bash_lint new-file）
**開立：** task_pr.py 2026-12-15 14:24:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-swe-20261422
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215/oh-my-moda
Head: 4a631609

本次修正與原因：
- PR #172 merge-guard FAIL（head ca8a17d3）：純文件任務但 PR 說明未寫「**純文件：** 是」；新增 oh-my-moda/tests/acceptance/SA-214.sh 與 CC-ALLTOOLS.sh 兩個 .sh 檔，觸 bash_lint new-file（BASH-LINT FAIL 2，oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1、SA-214.sh:1）。
- 修正：以 Python 重寫兩驗收腳本為 scripts/py/sa214_acceptance.py、scripts/py/cc_alltools_acceptance.py（輸出契約不變：每條印 PASS|FAIL|SKIP <#>，有 FAIL 則 exit 1），刪除原 .sh；docs/notes/swe/SA-214.md 補 2026-12-15 swe-20261423 筆記（結果／根因／教訓）。
- crates/ 無程式碼改動；本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（exit 0）。

**純文件：** 是

git log --oneline main..HEAD:
4a631609 SA-214: 合併 main 解決 PR #176 與 main 衝突，修正 handoff 三檔衝突記錄
fee6086f SA-214: 純文件任務標註＋驗收腳本 .sh 改寫為 Python（消除 bash_lint new-file）

驗收條件：merge-guard（bash_lint、crates/ 程式碼、純文件標註）、CI lint、review 通過；PR 紀錄 handoff/SA-214-merge-platform.md 由 task_pr.py 寫入；不合併、不直接執行 gh，推進器後續處理。
