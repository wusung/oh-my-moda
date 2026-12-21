**Task ID:** SA-209-swe-ommd-edit-failure-defect
**PR:** #561 https://github.com/wusung/oh-my-moda/pull/561
**分支：** SA-209-swe-ommd-edit-failure-defect-swe-20262126
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20262126
**Head：** fa0bddca11689c071ab574fc2ee403014e462511
**標題：** SA-209: ommd Edit command failure fix
**開立：** task_pr.py 2026-12-21 08:49:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-209-swe-ommd-edit-failure-defect
**分支:** SA-209-swe-ommd-edit-failure-defect-swe-20262126
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20262126/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-swe-20262126.md

**Background:** backlog SA-209-swe-ommd-edit-failure-defect 列為 Pending、High（line 413）。ommd agent 在 SA-209-swe-ommd worktree 嘗試修改 MCP 設定參數時 Edit 指令失敗，回報 "String not found in file"，導致 agent 卡在重試（違反 AGENTS.md §4.1 B.2）。PR #405 已合入 main 但仍殘留兩項缺陷：2-2.c BOM 寫回遺失、2-4 old_string 含 \r\n 比對失敗回歸。

**根因:** EditTool（crates/oh-my-moda-agent/src/tool/edit.rs）read_normalized 不回傳 BOM（故 write_preserving 無法寫回 BOM），且 old_string/new_string 未與檔案內容做相同的 \r\n/\r -> \n 正規化即比對。

**修改:**
- crates/oh-my-moda-agent/src/tool/edit.rs：read_normalized 偵測並回傳 BOM；write_preserving 寫回原 BOM 與 CRLF；old_string/new_string 與內容做相同 \r\n/\r -> \n 正規化後再比對與替換。
- crates/oh-my-moda-agent/src/tool/edit/tests.rs：新增 edits_utf8_bom_crlf_preserves_bom_and_line_ending 與 edits_crlf_old_string_with_crlf_matches；edits_utf8_with_bom 改為斷言保留 BOM。

**驗收條件:**
- cargo check --workspace --tests：通過（exit 0，僅既有預先警告）
- cargo test --workspace --no-fail-fast：edit 模組 9/9 通過（含新增 2 項）；其餘 target 全通過；唯 3 項 auth/credential 與 3 項 auth_status 測試失敗為 pre-existing 與本修改無關（環境無 credential store）

**git log --oneline main..HEAD:**
fa0bddca1 SA-209-swe-ommd-edit-failure-defect: 修復 ommd Edit 指令對 BOM/CRLF 跨行 old_string 失敗

改了哪些檔與原因: crates/oh-my-moda-agent/src/tool/edit.rs（修復 BOM 寫回與 old_string 換行正規化）、crates/oh-my-moda-agent/src/tool/edit/tests.rs（新增 BOM/CRLF 測試）。

不合併、不直接執行 gh（經 task_pr.py 處理），CI 仍為最終判定。

**已合入：** PR #561 bf0cad0de0dc6c9095e5a7fd2fd34f4c7f215262（pr_merge.py）
