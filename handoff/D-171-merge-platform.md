**Task ID:** D-171
**PR:** #658 https://github.com/wusung/oh-my-moda/pull/658
**分支：** D-171-swe-20262270
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-171-swe-20262270
**Head：** 8514deb7c2c8b0140bdd5422d676cc53af55c10a
**標題：** D-171: .worktreeinclude 不再放寬 worktree 寫入隔離
**開立：** task_pr.py 2026-12-23 09:40:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
repo 內的 `.worktreeinclude` 原本被當成額外允許寫入的路徑清單。內容為 `/` 或絕對路徑時，在一個 linked worktree 內執行的 ommd 可以寫入同一 repo 的另一個 linked worktree。本 PR 移除這條放行規則（REQ-189 FR-189-08 (e)、AC-189-12）。

## 行為變更

- `.worktreeinclude` 不再影響寫入權限。寫入同一 repo 的其他 linked worktree 一律拒絕，與沒有此檔時相同。
- 寫入目前的 worktree、主工作樹與 repo 外的行為不變，仍走一般權限流程。
- 本 PR 不含複製檔案的功能（SA-189）。

## 改動

- `tool/worktree_access.rs`：移除放行規則、`read_worktree_include`、`WORKTREE_INCLUDE` 與不再使用的 `path_within`，其餘規則重新編號。
- `loop_.rs`：只改一行註解。
- `worktree_access/tests.rs`：刪除 `test_path_within`，被測函式已移除。
- 新增端到端測試 `d171_worktree_include.rs`：`/`、絕對路徑、`../w2`、`*` 四種內容，各放在 w1 與主工作樹根目錄，以 bypassPermissions 執行 Write、Edit，並與沒有此檔的結果比較。

## 測試

- 修正前：`/` 與絕對路徑兩個測試失敗（w2 被寫入）；`../w2` 與 `*` 本來就被拒絕，屬回歸測試。
- 修正後：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 為 2336 passed、0 failed、4 ignored；`module_lint.py` 通過。

**2026-12-23 更新：** 併入含 #679 的 main，取得測試編譯修正；沒有衝突，沒有改動本任務的程式碼。本機只跑 module_lint，編譯與測試由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

併 main 解衝突：`loop_.rs` 採用 main 的 `check_before_run()`（D-148），本分支的註解改動移到 `loop_/file_gate.rs`。

**已合入：** PR #658 46e55f44af3ad3272fbe94ce44fac4ca0b257d32（pr_merge.py）
