**Task ID:** MAIN-CI-fail-408b7df52996
**PR:** #371 https://github.com/wusung/oh-my-moda/pull/371
**分支：** MAIN-CI-fail-408b7df52996-swe-20261804
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-408b7df52996-swe-20261804
**Head：** debc3f2723a8c6de74928e5ae1be5a44add4690c
**標題：** 修正 autocompact 測試暫存檔平行碰撞，使 set_percent_writes_settings CI 穩定通過
**開立：** task_pr.py 2026-12-19 12:44:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：MAIN-CI-fail-408b7df52996
分支：MAIN-CI-fail-408b7df52996-swe-20261804
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-408b7df52996-swe-20261804
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996.md
verify-fail：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996-verify-fail.md

本次修正與原因：
- PR #367 合入 main（408b7df52996）後，main CI build-test job 新失敗 `ommd::commands::autocompact::tests::set_percent_writes_settings`（CI NEWFAIL）。
- 本分支已含前任的設定鍵名修正（`autocompact` → `autoCompactWindow`，e490eacd1），本地單測通過；但測試暫存檔僅以執行緒 ID 命名（`ommd-autocompact-test-{threadId}.json`），CI 平行跨程序執行時執行緒 ID 可重複碰撞，導致檔案互相覆寫、讀回舊內容、斷言 Some("80%") 失敗。
- 於 `test_path()` 加入單調遞增序號（`ommd-autocompact-test-{threadId}-{n}.json`），與 main 上 SA-100（042fec1d7）相同做法。
- 新增 `docs/notes/swe/MAIN-CI-fail-408b7df52996.md` 筆記（結果／根因／教訓）。

git log --oneline main..HEAD：
debc3f272 MAIN-CI-fail-408b7df52996: 修正 autocompact 測試暫存檔平行碰撞，使 set_percent_writes_settings CI 穩定通過

改了哪些檔：
- crates/oh-my-moda-cli/src/commands/autocompact/tests.rs：test_path() 暫存檔名加單調序號，避免平行測試碰撞。
- docs/notes/swe/MAIN-CI-fail-408b7df52996.md：新增本輪筆記。

驗收條件：
- `cargo check --workspace --tests`：通過（exit 0，僅預先存在的 dead-code warning）。
- `cargo test --workspace --no-fail-fast`：`set_percent_writes_settings ... ok`；其餘失敗（d018_input_echo、sa201_paste_collapse）為 PTY/模擬模型環境相關 pre-existing 失敗，與本任務無關（前任筆記已記錄）。
- `module_lint.py --report`：未引入新違規（唯一違規 tool_render.rs 為預先存在，未碰過）。

**已合入：** PR #371 c83ca29729183ddbc0fe6440c672ac3e703fa83c（pr_merge.py）

## 封存（lead，2026-12-19）

經事實核對，MAIN-CI-fail-408b7df52996 的合併單：分支 MAIN-CI-fail-408b7df52996-swe-20261804 無本地 worktree、無本地分支（僅有 remotes/origin/MAIN-CI-fail-408b7df52996-swe-20261804，不操作遠端參照）；main 上有 MAIN-CI-fail-408b7df52996 相關 commit（PR #371 合併 commit c83ca2972、修正 commit debc3f272、合入收尾報告 3040d22cc、收尾完成 ed6b7d217），分支已合入 main；交接單自記「已合入：PR #371 c83ca29729183ddbc0fe6440c672ac3e703fa83c（pr_merge.py）」。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）**交接單路徑：** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-408b7df52996-merge-platform.md
