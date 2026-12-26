**Task ID:** D-295
**PR:** #859 https://github.com/wusung/oh-my-moda/pull/859
**分支：** D-295-swe-20262486
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-295-swe-20262486
**Head：** df0e678d4d0a5513b9b7537db96b3fe4310affbe
**標題：** D-295: /compact unknown command in interactive mode
**開立：** task_pr.py 2026-12-26 21:16:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-295 互動模式 `/compact` 為未知命令（Highest，backlog line 600）。`crates/oh-my-moda-agent/src/tool/skill/cli_commands.rs:9` 把 `compact` 列為 CLI 命令名稱，但互動模式斜線分派無對應處理；`compact` 實作存在於 `history/compaction.rs`。導致 `/compact` 回 `Unknown command: /compact`，AC-308-12 #12 FAIL。qa 2026-12-26 已實測失敗。D-198 列維持 Deployed。

Scope: 修正 `crates/oh-my-moda-agent/src/tool/skill/cli_commands.rs`，讓互動模式 `/compact` 接到既有壓縮實作（`history/compaction.rs`）；回合中排入的 `/compact` 於回合結束後執行（AC-308-12）。只改本任務的問題，不改其他行為。

Acceptance Criteria: 測試排入 m1、`/compact`、m3 → m1、m3 隨工具結果送出、`/compact` 於回合結束後執行；`cargo test --workspace --no-fail-fast` 通過；qa 重跑 D-198 #12、#14。

**已合入：** PR #859 edca6d1bda794522329567811d57e59ae1915c84（pr_merge.py）
