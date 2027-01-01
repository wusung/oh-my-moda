**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** bf29653f4a4f21cfc53f09a5aaf62da0e787af31
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-01 20:17:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901

## 本次修正與原因（重推 PR #1213）

前一輪 merge-guard 因 `handoff/SA-069-lead.md` 被帶入任務分支擋下；已由 9146c31918 以 merge-base 還原，`git diff <merge-base> HEAD -- handoff/` 為空，任務分支不再異動 handoff/。

本次修正（純代碼缺陷，AC-069-05）：

`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`：`run_purge_path` 在查無資料且無背景工作的分支，`eprintln` 正確訊息到 stderr 後，又呼叫 `notes.print_remaining()` 以 `println!` 將「Not deleted: ~/.moda/checkpoints …」、「Not deleted: ~/.claude/usage-data …」寫入 stdout，再 `exit(1)`；違反「結束碼 1、stderr 印完整訊息、stdout 為空」。移除該分支的 `notes.print_remaining()`。

`oh-my-moda/crates/oh-my-moda-cli/tests/it/sa069_purge_no_data.rs`：補強 `assert_no_data`，分別斷言 stderr 含完整訊息、`stdout.is_empty()`、snapshot 前後檔案不變；移除 `session_without_cwd_exits_one` 中對「Kept 1 session(s)」的斷言（該訊息印在 stdout，與 stdout 為空衝突）。

`docs/notes/swe/SA-069.md`：補 `## 2027-01-01 swe-20262981` 筆記（結果／根因／教訓）。

## git log --oneline main..HEAD

$(git log --oneline main..HEAD)

## 驗收條件（REQ-069）

- `ommd purge <path>` 查無 project data → 結束碼 1，stderr 印完整訊息，stdout 為空，檔案不變（AC-069-05、FR-069-06、AC-069-19）。
- `--all` 全無資料維持結束碼 0。
- 有執行中背景工作時維持現行行為（exit 0）。

## 驗證結果（GitHub quick_test）

- `quick_test test oh-my-moda-cli sa069_`: QUICK PASS，6 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53136813631
