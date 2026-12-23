**Task ID:** D-129
**PR:** #633 https://github.com/wusung/oh-my-moda/pull/633
**分支：** D-129-swe-20262223
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-129-swe-20262223
**Head：** 58e547eb79b637f028fae1bbb57471f25a7a429a
**標題：** D-129: 修正 mcp 測試切換工作目錄造成的測試互擾
**開立：** task_pr.py 2026-12-23 00:10:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
本機以 `cargo test` 執行時，mcp 測試會切換整個行程的工作目錄，使同時執行的 plugin install 測試隨機失敗。本 PR 讓兩者共用同一把鎖。只改測試檔，產品碼、逾時值與斷言不變。

**根因（strace 已證實）：** install 測試啟動的 `sh` 繼承到 mcp 測試的暫存目錄，該目錄隨即被刪除，`sh` 在 stderr 印出 `getcwd() failed: No such file or directory`，使 `commandPrinted` 誤為 true。

**改動：**
- `mcp/tests.rs`：新增 `CwdGuard`，先取鎖再讀目前目錄，離開範圍（含 panic）時還原，且早於暫存目錄刪除。
- `mcp/add_json/tests.rs`：改用 `CwdGuard`，修正取鎖前就讀目前目錄的問題。
- `plugin/install/tests.rs`：7 個會啟動 `sh` 的測試取得同一把鎖。
- 取鎖都容忍 poison，一個測試失敗不會連帶其他測試失敗。

**驗證：**
- mcp 與 plugin install 測試同跑：修正前 95 輪失敗 5 輪，修正後 120 輪失敗 0 輪。
- `cargo check --workspace --tests` 與 module lint 通過。
- `cargo test --workspace --no-fail-fast`：2094 passed、2 failed，失敗都在 `d018_input_echo`。單獨重跑 3 次有 1 次失敗，屬偶發；任務單列為不處理，本 PR 也沒有改到它執行的程式碼。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #633 8ff2ba27d24ed8ff88cb6ebc54ef6a9020c0733b（pr_merge.py）
