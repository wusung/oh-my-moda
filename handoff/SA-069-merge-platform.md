**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** d5d3a65b18c6d66279ea33ca0f5eafe7a9d6e72b
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-01 22:58:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
派工單：本工作樹 AGENTS.md（推進器 swe-fix-start 產出；/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-swe-20262996.md 無獨立檔）
退回紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-verify-fail.md
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-069-merge-platform.md（PR #1213）

## 本次修正與原因（重推 PR #1213）

HEAD d5d3a65b18（swe-20262996 輪新 commit）未新增程式碼行為變更；全部 purge 程式碼修正已在 e6715a9494 就緒：
- `run_purge_path` 查無資料且無背景工作時：stderr 印 `No ommd project data found for …`，完全無資料時 stdout 為空並以 1 結束（AC-069-05）；若仍有保留項目（held sessions/background jobs/entries/trust 等），以 `has_remaining()` 判斷，在 `exit(1)` 前呼叫 `notes.print_remaining()` 列印保留資訊（修復 sa089/sa344 四項合併輸出斷言）。
- `handoff/` 相對 merge-base 無異動（merge-guard 已合規）。
- 新增 `tests/it/sa069_purge_no_data.rs` 並已登記 `tests/it/main.rs` 字母序；`docs/usage.md` purge 小節標註查無資料以結束碼 1 結束（v0.12.0 起，尚未出版）。

本輪（swe-20262996）僅補寫 `docs/notes/swe/SA-069.md` 第 `2027-01-01 swe-20262996` 節（結果／根因／教訓），與程式碼修正同一 commit d5d3a65b18。

尚未過項目（未動，屬其他 REQ）：CI run 53145805607 `CI NEWFAIL 1 sa305_mcp_tools::ac07_tools_list_is_bounded_by_mcp_timeout`。該測試屬 SA-305 MCP tools/list 與 MCP_TIMEOUT 計時範圍，與本次 purge 變更無因果（同一次 CI 中 purge 測試未列入失敗；未動任何 sa305 檔），依「只修本任務的問題」不實作，重推後若再次失敗請由 SA-305 負責方 triage。此處註明未做原因。

## git log --oneline main..HEAD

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

## 改了哪些檔與原因

- docs/notes/swe/SA-069.md：補寫 swe-20262996 筆記節。（此輪唯一變更；程式碼已於 e6715a9494 等先前 commit 完成。）

## 驗收條件（REQ-069）

- `ommd purge <path>` 查無 project data → 結束碼 1，stderr 印完整訊息，stdout 為空，檔案不變（AC-069-05、FR-069-06、AC-069-19）。
- `--all` 全無資料維持結束碼 0。
- 有執行中背景工作時維持現行行為（exit 0）。

## 驗證結果

- `quick_test.py test oh-my-moda-cli purge`: QUICK PASS，run 53154891396：65 passed, 0 failed（sa069_purge_no_data、sa089_purge_sessions、sa344_purge_background、sa344_purge_tool_results、sa344_purge_entries 全過）。
