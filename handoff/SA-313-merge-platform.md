**Task ID:** SA-313
**PR:** #632 https://github.com/wusung/oh-my-moda/pull/632
**分支：** SA-313-swe-20262222
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-313-swe-20262222
**Head：** 8f66b171b1ed74061153ec983c792f2d65580920
**標題：** SA-313: Read 支援分頁、行號與輸出上限
**開立：** task_pr.py 2026-12-23 00:00:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Read 新增 `offset`／`limit`、行號與輸出上限（REQ-250 FR-250-01-01～03、REQ-294 FR-294-06、FR-294-10）。分頁邏輯在新檔 `tool/read/page.rs`。

## 行為變更
- 每行輸出改為「行號＋Tab＋內容」。工具說明寫明行號不屬於檔案內容，Edit 的 `old_string` 不得包含行號。
- 未指定範圍：檔案超過 256 KB 報錯；輸出超過 25,000 tokens 時回傳第一頁，並在 `notice` 欄位附 `PARTIAL view`（已回傳行數、總行數、下一頁的 `offset` 與 `limit`）。
- 指定範圍：逐行讀取，不把整檔載入記憶體；超過 token 上限報錯，並附放得下的 `limit`。
- 單行就超過上限時報錯，不截斷。
- 空檔案或 `offset` 超過檔尾時回覆總行數，不算失敗。
- 行尾的 `\r` 與檔首的 UTF-8 BOM 不再輸出。
- token 上限可用 `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` 調整，只採用正整數。

## 測試
- 新增 `sa313_read_paging.rs`（15 項，修正前 12 項失敗）、`page/tests.rs`（5 項）、`sa313_read_then_edit.rs`（`ommd -p` 對本機 stub，先 Read 再 Edit）。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：2117 項通過、0 失敗、1 ignored。
- `module_lint.py`：OK。

## 已知限制
`fs` 工具的 `operation=read` 仍沒有行號與上限，不在本單範圍，已回報 lead。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
