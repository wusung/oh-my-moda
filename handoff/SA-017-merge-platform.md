**Task ID:** SA-017
**PR:** #797 https://github.com/wusung/oh-my-moda/pull/797
**分支：** SA-017-swe-20262361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**Head：** 733c9a51de266fb8b3341ef2eeab1aa10d4717e5
**標題：** SA-017: 確實限制工具（含 SA-050 第 1 批）
**開立：** task_pr.py 2026-12-25 02:49:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-017（含 SA-050 第 1 批）
**分支：** SA-017-swe-20262361
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-swe-20262414.md（verify-fail 修正輪，swe-20262414）

**本輪結果：** 派工依據為 `handoff/SA-017-verify-fail.md` 第三段（ba6dd8b89）「刪掉既有行為」。該項已在 3f882691f 修正（swe-20262411），本輪未改程式碼，只補筆記（`docs/notes/swe/SA-017.md` 2026-12-25 swe-20262414 節）。

**未做的條件（逐條說明）：**
- **AC-050-04（外掛 skill 內嵌 `` !`touch <檔>` ``）未實作、未驗收。** 依 lead 裁決（2026-12-25，`handoff/SA-017-verify-fail.md` 第三段）延後到 SA-331（REQ-302，Pending）；SA-331 驗收加入 AC-050-04。ommd 沒有 skill 內嵌 shell 的執行路徑（`loop_/skill_call.rs` 只把技能內文送入請求，無 `!` 展開）。
- **AC-016-11 SessionStart 實測**：SessionStart 屬 SA-346（Blocked，REQ-309）第一批，等 SA-346 部署後補驗（PM 釐清）。
- **AC-016-09 第四案的 `ReadMcpResourceDirTool`**：ommd 沒有此工具（REQ-250 範圍），本單不斷言。

**測試（worktree oh-my-moda/ 實跑，HEAD 733c9a51d）：**
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：exit 0；327 個 test result 行，合計 4516 passed、0 failed。

**Commits（git log --oneline main..HEAD）：**
