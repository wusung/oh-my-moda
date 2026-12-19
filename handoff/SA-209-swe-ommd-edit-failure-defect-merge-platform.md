**Task ID:** SA-209-swe-ommd-edit-failure-defect
**PR:** #405 https://github.com/wusung/oh-my-moda/pull/405
**分支：** SA-209-swe-ommd-edit-failure-defect-swe-20261858
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20261858
**Head：** 0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92
**標題：** SA-209: ommd Edit command failure fix
**開立：** task_pr.py 2026-12-19 23:18:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-209-swe-ommd-edit-failure-defect
**分支:** SA-209-swe-ommd-edit-failure-defect-swe-20261858
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20261858/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-swe-20261858.md

**Background:** backlog SA-209-swe-ommd-edit-failure-defect 列為 Pending、High（line 335）。ommd agent 在 SA-209-swe-ommd worktree 嘗試修改 MCP 設定參數時 Edit 指令失敗，回報 "String not found in file"，可能為檔案格式差異（換行、編碼）或 agent 未先 Read 檔案即嘗試 Edit，導致 agent 卡在重試中，違反 AGENTS.md §4.1 B.2。

**根因:** EditTool（crates/oh-my-moda-agent/src/tool/edit.rs）使用 fs::read_to_string 讀取檔案後直接比對 old_string，未處理 UTF-8 BOM 與 CRLF 換行差異。agent 先 Read 檔案（內含不可見 BOM/CRLF）再從輸出複製 old_string，導致 Edit 回報 "String not found in file" 並卡在重試。

**修改:**
- crates/oh-my-moda-agent/src/tool/edit.rs：讀取時去除 BOM（UTF-8/UTF-16 LE/BE）、將 \r\n/\r 正規化為 \n 進行比對；寫回時保留原始換行風格（CRLF 檔案寫回 CRLF）。
- crates/oh-my-moda-agent/src/tool/edit/tests.rs：新增 edits_utf8_with_bom 與 edits_crlf_preserves_line_ending 單元測試。

**驗收條件:**
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（唯一失敗項 commands::plugin::install::tests::install_command_exit_one_sets_command_failed 為與本修改無關的 pre-existing 失敗，未碰 plugin 程式碼）
- edit 工具單元測試 7/7 通過（含新增 2 項 BOM/CRLF 測試）

**git log --oneline main..HEAD:**
0f5f7b677 SA-209-swe-ommd-edit-failure-defect: 修復 ommd Edit 指令對 BOM/CRLF 檔案失敗

改了哪些檔與原因: crates/oh-my-moda-agent/src/tool/edit.rs（修復 Edit BOM/CRLF 失敗）、crates/oh-my-moda-agent/src/tool/edit/tests.rs（新增 BOM/CRLF 測試）。

不合併、不直接執行 gh（經 task_pr.py 處理），CI 仍為最終判定。

**已合入：** PR #405 1299990dbfc8d97eeae058adfce0c7e11bc9916b（pr_merge.py）

**已合入：** PR #405 1299990dbfc8d97eeae058adfce0c7e11bc9916b（pr_merge.py）
