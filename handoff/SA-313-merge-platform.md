**Task ID:** SA-313
**PR:** #632 https://github.com/wusung/oh-my-moda/pull/632
**分支：** SA-313-swe-20262222
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-313-swe-20262222
**Head：** 2faf2a3fa119307fad73ef8ccc69e2bce00f15ad
**標題：** SA-313: Read 支援分頁、行號與輸出上限
**開立：** task_pr.py 2026-12-23 01:35:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-313
分支：SA-313-swe-20262222
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-313-swe-20262222

Read 新增 `offset`／`limit`、行號與輸出上限（REQ-250 FR-250-01-01～03、REQ-294 FR-294-06、FR-294-10）。分頁邏輯在新檔 `tool/read/page.rs`。

## 本次重推
- 前次 CI（run 51103235706）只有 `d128_classifier_unclear_reply_is_refused_in_interactive_mode` 失敗。這是 main 既有的競態（D-149）：核准詢問的答案被 Esc 監看器先讀走。它與 Read 無關，依 lead 裁決不在本 PR 修正，也不改該測試。D-149 修正前，CI 仍可能偶發同一失敗。
- 本次只併入 main 並補筆記，SA-313 的程式碼沒有變動。

```
2faf2a3fa SA-313: 併入 main 並補記 CI 失敗原因（D-149 既有競態）
65adddce1 Merge branch 'main' into SA-313-swe-20262222
8f66b171b SA-313: Read 支援分頁、行號與輸出上限
```

## 行為變更
- 每行輸出改為「行號＋Tab＋內容」。工具說明寫明行號不屬於檔案內容，Edit 的 `old_string` 不得包含行號。
- 未指定範圍：檔案超過 256 KB 報錯；輸出超過 25,000 tokens 時回傳第一頁，並在 `notice` 欄位附 `PARTIAL view`（已回傳行數、總行數、下一頁的 `offset` 與 `limit`）。
- 指定範圍：逐行讀取，不把整檔載入記憶體；超過 token 上限報錯，並附放得下的 `limit`。
- 單行就超過上限時報錯，不截斷。
- 空檔案或 `offset` 超過檔尾時回覆總行數，不算失敗。
- 行尾的 `\r` 與檔首的 UTF-8 BOM 不再輸出。
- token 上限可用 `CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS` 調整，只採用正整數。

## 驗收條件與測試
- AC-250-01-01～02、AC-294-08，以及 300 KB、範圍超限、單行超長、中文與 emoji、CRLF：`sa313_read_paging.rs`（15 項，修正前 12 項失敗）、`page/tests.rs`（5 項）。
- 先 Read 再 Edit：`sa313_read_then_edit.rs`（`ommd -p` 對本機 stub）。
- 併入 main 後（65adddce1）：`cargo check --workspace --tests` 通過；`module_lint.py` OK。
- 全套測試分 cli 與其餘 crate 兩組並行：2190 項通過、1 項失敗、2 ignored。
- 失敗的是 `sa118_interrupt` 的 `second_sigint_ends_process_and_kills_interrupt_hook`，本 PR 沒有改到中斷相關程式。單獨重跑該檔 5 次，每次 7 項通過；全套沒有再重跑。D-094、RELEASE-v0.8.0-d123-update 的 PR 紀錄有相同失敗，成因未查明，已回報 lead。

## 已知限制
`fs` 工具的 `operation=read` 仍沒有行號與上限，不在本單範圍，已登錄為 D-147。

**已合入：** PR #632 c5b462713923bf6195f83c968dd538a7c695a2a3（pr_merge.py）
