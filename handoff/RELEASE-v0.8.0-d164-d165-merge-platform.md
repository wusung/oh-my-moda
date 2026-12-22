**Task ID:** RELEASE-v0.8.0-d164-d165
**PR:** #656 https://github.com/wusung/oh-my-moda/pull/656
**分支：** RELEASE-v0.8.0-d164-d165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d164-d165
**Head：** 476c962cab81999932965be5e4f6c62c560ba90c
**標題：** D-164、D-165: 限縮 scratchpad 免詢問範圍，purge 不再刪使用者資料
**開立：** task_pr.py 2026-12-23 05:04:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**合入時機由 rel-triage 通知。** 收到通知前請不要合入。

把 v0.8.0、v0.9.0、v0.10.0 三條出版線的兩項修正送回 main。

- **Task ID：** RELEASE-v0.8.0-d164-d165（D-164、D-165）
- **分支：** RELEASE-v0.8.0-d164-d165
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d164-d165
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d164-d165-rel-swe-20262262.md

```
476c962ca D-165: purge 只移除專案條目，不刪專案目錄內的檔案
4dc48710c D-164: scratchpad 權限豁免改以工具與實際路徑判斷
```

## D-164：scratchpad 的免詢問豁免可被繞過

原本只比對參數開頭是不是 scratchpad 路徑，所以 `<scratchpad>/x; touch <外部檔>` 這類 bash 命令，以及用 `..` 離開 scratchpad 的寫入，都不詢問就執行。

- bash 一律走一般權限流程。
- 檔案工具先解析出實際路徑（`..`、符號連結、懸空連結），確認在 scratchpad 內才免詢問。
- deny 規則仍優先；scratchpad 內的正常讀寫仍免詢問。

改動：agent 的 `scratchpad.rs`、`loop_.rs`（一行）與測試。

## D-165：`ommd purge` 刪掉使用者的設定與檔案

原本會清掉 `~/.claude.json` 的 `mcpServers` 等其他頂層鍵，並刪除專案根目錄下使用者自己的 `tasks/`、`transcripts/`、`file-history/`。

- 只移除該專案的條目（`--all` 只清空 `projects`），其他內容不變。
- 不再刪除或列出專案目錄內的檔案。
- `~/.claude.json` 無法讀取、不是合法 JSON，或頂層、`projects` 不是物件時，在刪除任何資料前停止，結束碼非零；`--dry-run` 相同。
- 原子寫入，保留檔案權限與符號連結。
- 備份不覆寫舊的，摘要會印出備份路徑。

改動：cli 的 `commands/purge.rs`、新檔 `commands/purge/claude_json.rs` 與測試。

## 與出版線版本的差異

main 的 `Generation`、`GenerationChunk` 多了 `thinking` 欄位（D-089），因此在 `tests/d164_scratchpad_scope.rs` 補 3 處欄位。產品碼與斷言和出版線相同。

## 驗證

- `cargo check --workspace --tests` 通過。
- scratchpad 單元 14、d164 整合 13、purge 單元 10、purge 整合 14，全部通過。
- 驗收腳本以本分支的執行檔跑：`D-164.sh` 41 PASS、`D-165.sh` 36 PASS，都沒有 FAIL。
- `MODULE-LINT OK 582`，沒有調高基準。
- 完整測試沒有在本機跑，以本 PR 的 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #656 ca981ca76a32d31b1c2a40a0d24188b5418ba8f1（pr_merge.py）
