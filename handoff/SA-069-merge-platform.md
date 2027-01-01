**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** e6715a94942c8aab719872a7591edbf06b35714d
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-01 21:34:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901

## 本次修正與原因（重推 PR #1213）

前一輪 CI FAIL（run 53137233218）：sa089_purge_sessions::ac_069_11_undetermined_sessions_are_kept_unless_all、
sa089_purge_sessions::remaining_user_files_are_named_but_not_shown、
sa344_purge_background::ac_069_16_unknown_projects_need_all、
sa344_purge_tool_results::output_without_a_session_needs_all 四項測試失敗。

根因：`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs` 的 `run_purge_path` 在
`all_items.is_empty() && notes.background_running.is_empty()` 時直接 `exit(1)`，未呼叫
`notes.print_remaining()`；保留的會話／背景工作資訊（如 "Kept N session(s)"）因此不列印，
導致以 stdout+stderr 合併斷言的測試失敗。

修正：新增 `Notes::has_remaining()`（commands/purge/notes.rs）。當查無資料且無背景工作但仍有
保留項目時，在 `exit(1)` 前呼叫 `print_remaining()` 列印保留資訊；僅「完全無資料」時略過，
維持 stdout 為空（AC-069-05）。同步修正 sa089_purge_sessions 單一路徑 i==2 的斷言預期，
使其符合「查無資料時 stdout 為空」的規格。

## git log --oneline main..HEAD

e6715a9494 SA-069: 修正 purge 查無資料時 exit 1 仍列印保留項目
bf29653f4a SA-069: purge 查無資料時 stdout 為空，移除空分支的 notes.print_remaining()
9146c31918 SA-069: 將 handoff/SA-069-lead.md 還原至 merge-base 版本（task PR 不得異動 handoff/）；補寫 swe 筆記
2daf271bc8 SA-069: 寫入 handoff Reply 完成回報
94de1cfdd4 SA-069: fix sa089 test --all third -y expectation
e3c9c7be47 SA-069: purge 查無資料時結束碼為 1，移除除錯輸出
ab34e02efc SA-069: use assert_eq! to show actual exit code in test failure
21c7ce9952 SA-069: use panic to show actual exit code in test failure
c5f566683a SA-069: include stdout/stderr in assert failure messages
47c9a47f3c SA-069: add debug output to failing purge no-data tests
5a92cf5b39 SA-069: 簡化 assert 訊息，僅印實際 exit code
28c0c7118c SA-069: 讓 assert_no_data 的 panic 訊息顯示實際 exit code
104bf84591 SA-069: 修正 sa069 測試兩處錯誤
4c568a70ff SA-069: 修正 sa069_purge_no_data.rs 與 sa344_support API 不符
69a3a2a378 SA-069: 修正 sa069_purge_no_data.rs 將 &String 傳入 &[&str] 參數的型別錯誤
b1f91dd643 SA-069: 修正 purge_cmd 將 home 移動後又借用的編譯錯誤
dd87101b7c SA-069: purge <path> 查無資料時以結束碼 1 結束

## 驗收條件（REQ-069）

- `ommd purge <path>` 查無 project data → 結束碼 1，stderr 印完整訊息，stdout 為空，檔案不變（AC-069-05、FR-069-06、AC-069-19）。
- `--all` 全無資料維持結束碼 0。
- 有執行中背景工作時維持現行行為（exit 0）。

## 驗證結果（本機 cargo test）

- `cargo test -p oh-my-moda-cli --test it -- purge`: 65 passed, 0 failed
- `sa089_purge_sessions::ac_069_11_undetermined_sessions_are_kept_unless_all`: PASS
- `sa089_purge_sessions::remaining_user_files_are_named_but_not_shown`: PASS
- `sa344_purge_background::ac_069_16_unknown_projects_need_all`: PASS
- `sa344_purge_tool_results::output_without_a_session_needs_all`: PASS
- `sa069_purge_no_data::nonexistent_path_exits_one`: PASS
- `sa069_purge_no_data::exists_but_no_data_exits_one`: PASS
- `sa069_purge_no_data::session_without_cwd_exits_one`: PASS
- `sa069_purge_no_data::running_background_session_keeps_exit_zero`: PASS

handoff/ 未異動（相對 merge-base 為空）。
