**Task ID:** SA-086
**PR:** #223 https://github.com/wusung/oh-my-moda/pull/223
**分支：** SA-086-swe-20261514
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514
**Head：** 0ee67de281aad666f7b618e3347753494ff62871
**標題：** Redo mcp 子命令驗收修正（add_json 缺 type 預設 stdio，並對齊驗收腳本 #2/#5/#6 與 AC-066）
**開立：** task_pr.py 2026-12-16 22:21:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-086
分支：SA-086-swe-20261514
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-swe-20261522.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514 log --oneline main..HEAD`：
0ee67de2 SA-086: 修正 mcp add-json 缺 type 欄位時的型別錯誤（預設 stdio）
d43c4f66 SA-086: Redo mcp 子命令驗收修正

本次修正與原因：
- 修正 commands/mcp/add_json.rs：JSON 缺 `type` 欄位時預設 stdio 的邏輯寫成 `let kind = if parsed.kind.is_empty() { "stdio" } else { &parsed.kind };`，`parsed.kind` 為 `String`，兩分支型別 `&str` 與 `&String` 不一致，編譯失敗（E0308），`cargo check --workspace --tests` 不會通過，與 PR #223 合併單宣稱「cargo check 已通過」矛盾，阻斷合入 main。改為 `let kind: &str = if parsed.kind.is_empty() { "stdio" } else { parsed.kind.as_str() };`，讓 stdin JSON {"command":"true"} 缺 type 時預設 stdio 並成功註冊（AC-066-04）。測試 add_json_missing_type_defaults_to_stdio 已在原 commit d43c4f66 中新增。
- 本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全量綠（唯一 commands::import::tests::build_plan_codex_extracts_model_from_toml 為與本任務無關的 import 順序性 flake，孤立執行通過，CI 仍為最終判定）。
- 筆記：docs/notes/swe/SA-086.md 增加 2026-12-16 swe-20261522 節（結果/根因/教訓），與修正同一個 commit (0ee67de2)。

驗收條件（REQ-066 AC-066-01~06，見 SA-086-merge-platform.md）：
- AC-066-01：mcp add test-stdio -- node -v 後 mcp list 含 test-stdio。
- AC-066-02：mcp add --transport http sentry … 後 transport 為 http；remove 後 get sentry 非零且「找不到伺服器」。
- AC-066-03：.mcp.json 未核准伺服器 list 顯示 ⏸ Pending approval，不建立連線。
- AC-066-04：add-json ws … 成功註冊；stdin JSON {"command":"true"} 預設 stdio 成功註冊。
- AC-066-05：mcp login --no-browser <name> 印出授權 URL，不開啟瀏覽器。
- AC-066-06：reset-project-choices 清除本專案 .mcp.json 核准/拒絕狀態。

範圍：只修本任務的實作缺陷（add_json.rs E0308 編譯失敗）；不碰退回檔註明屬其他任務或非本實作缺陷的條件。
