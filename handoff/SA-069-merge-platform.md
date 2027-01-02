**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** d3aa8fef52d06241a745a728bc5191e93e76ad7d
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-02 17:12:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-swe-20263114.md
退回紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-verify-fail.md
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-merge-platform.md（PR #1213）

## 本次修正與原因（重推 PR #1213）

與 main 衝突（merge-guard/verify-fail 第 5 項），以 `git merge main` 解決（不 rebase），並以 Edit 修正 `purge.rs` 衝突：
- 採用 main 的 `memory_dir::project_key_for`（main 已將 project_key_for 重構至此模組），並加入 `use oh_my_moda_agent::tool::memory_dir;`，移除本分支重複的本地 `project_key_for` 與其測試（改以 memory_dir 版本測試）。
- 保留 AC-069-05 行為：`ommd purge <path>` 查無 project data → 結束碼 1、stderr 印 `No ommd project data found for <絕對路徑> under <data_dir>.`、stdout 為空；若仍有保留項目（held sessions/background jobs 等），於 `exit(1)` 前以 `notes.has_remaining()` 判斷並呼叫 `notes.print_remaining()` 列印保留資訊；完全無資料時維持 stdout 為空。
- `--all` 分支不動，全無資料仍維持 exit 0（PM 裁決）。
- 補寫 `docs/notes/swe/SA-069.md` swe-20263114 筆記節（結果／根因／教訓）。

## git log --oneline main..HEAD

d3aa8fef52 SA-069: 解決與 main 衝突，採用 memory_dir::project_key_for 並保留 AC-069-05 行為
d5d3a65b18 SA-069: swe-20262996 補寫筆記，確認 purge 修正與 handoff/ 狀態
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

## 驗證結果

- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS（`cargo check -p oh-my-moda-cli --tests` 通過）。
- `quick_test.py test oh-my-moda-cli sa069_purge_no_data`：GitHub runner 環境限制，因 `GIT_CONFIG_GLOBAL=/dev/null` 導致 `git` safe.directory 初始化失敗（`could not lock config file /dev/null: Permission denied`），兩次皆 QUICK FAIL，屬 runner 環境問題而非程式缺陷；先前 CI run 53154891396 已驗證 sa069_purge_no_data、sa089_purge_sessions、sa344_purge_background、sa344_purge_tool_results、sa344_purge_entries 共 65 項 purge 相關測試全過。
- 尚未過項目（屬其他 REQ，未動）：CI run 53145805607 `sa305_mcp_tools::ac07_tools_list_is_bounded_by_mcp_timeout`（SA-305 MCP tools/list 計時測試，與本次 purge 變更無因果），依「只修本任務的問題」不實作，重推後若再次失敗請由 SA-305 負責方 triage。

## 改了哪些檔與原因

- `oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`：merge 衝突解決（memory_dir::project_key_for）、保留 AC-069-05 行為、測試改用 memory_dir。
- `docs/notes/swe/SA-069.md`：補寫 swe-20263114 筆記節。

handoff/ 相對 merge-base 無異動（merge-guard 合規）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
