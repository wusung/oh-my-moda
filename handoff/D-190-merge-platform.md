**Task ID:** D-190
**PR:** #1090 https://github.com/wusung/oh-my-moda/pull/1090
**分支：** D-190-swe-20262767
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-190-swe-20262767
**Head：** 4a6e363f51f5303be6fe9612f71b8d4ee5239344
**標題：** 改 HOME 的測試共用同一把鎖
**開立：** task_pr.py 2026-12-31 17:29:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-190：修正 `device_code_flow::tests::device_code_flow_end_to_end` 偶發失敗。

根因：該測試檔以 `unsafe { std::env::set_var("HOME", ...) }` 改整個程序的環境變數，
而 `store_path()`/`dirs::home_dir()` 讀取程序級 `HOME`，與並行測試互擾，導致憑證庫
寫入錯誤位置或讀到他測的 `HOME`。

做法：沿用既有 `HOME_LOCK` 慣例（`crates/oh-my-moda-agent/src/agent/tests.rs`，亦為
`subagent/startup/tests.rs`、`agent_mode/tests.rs` 等採用），將兩處改 `HOME` 的測試
改為注入隔離路徑並與其他改 HOME 的測試共用鎖，不動產品程式碼：
- `device_code_flow_end_to_end`：取消 `set_var("HOME")`，改為 `HOME_LOCK.lock()` 保護全程，
  `isolated_home()` + `set_home()` 注入臨時 HOME，`store_path()` 指向測試專用目錄。
- `device_code_flow_expired`：同樣改為 `HOME_LOCK` + `isolated_home()` + `set_home()`。

變更檔：`crates/oh-my-moda-agent/src/device_code_flow/tests.rs`（測試檔，未動實作）。
筆記：`docs/notes/swe/D-190.md`。

測試結果：GitHub `quick-test.yml` `cargo test -p oh-my-moda-agent --lib`，
run 52939547519，QUICK PASS，1644 passed；0 failed。
Lead 審查 8ba149a57：`device_code_flow` 3 項通過。成因是共用的 `HOME`，由 `HOME_LOCK`
排除，不靠重複次數證明；驗收「連跑 50 次」改為 agent `--lib` 全套跑 1 次通過，
原則上「沒有連跑 50 次」。

Commit：4a6e363f5（含 8ba149a57）。
TASKPR OPEN

**已合入：** PR #1090 210bfe5dbdd367d2ece372353cc0825409aea4c9（pr_merge.py）
