**Task ID:** D-335
**PR:** #1044 https://github.com/wusung/oh-my-moda/pull/1044
**分支：** D-335-swe-20262704
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-335-swe-20262704
**Head：** 98e23e5b4b1a04c9e994a294c373423d1176171f
**標題：** Edit 支援 replace_all，失敗訊息附行號
**開立：** task_pr.py 2026-12-30 19:23:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-335
分支: D-335-swe-20262704
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-335-swe-20262704
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-335-swe-20262704.md

## 目的

近 7 天 ommd 的 Edit 失敗率約 13%，主因是 `old_string` 找不到或不唯一。

## 行為變更（寫入 changelog）

- Edit 新增 `replace_all`，設為 `true` 時取代全部相符處，與 Claude Code 相同。核准提示、差異畫面與 `PostToolUse` 的 `replaceAll` 都使用實際的值。
- 找不到或不唯一時，訊息前段改為 Claude Code 的文字，後段附上行號。行號是 ommd 的差異。訊息不含檔案內容。
- `old_string` 與 `new_string` 相同時直接回報錯誤，不讀檔也不寫入。

## 改動

- `tool/edit.rs`：`replace_all` 的解析與取代；字串 `"true"`、`"false"` 先換成布林值，檢查與 hook 看到的才一致。
- `tool/edit/locate.rs`（新檔）：產生行號。檔案超過 20,000 行或 `old_string` 超過 200 行時不找最接近的位置。
- 既有測試 `boot2_tool_loop`、`d215_tool_style` 改用新的錯誤訊息。
- 使用說明與開發筆記。

## 測試（GitHub Actions）

以下都在 `9fa124004` 執行，0 失敗。之後只併入 main；衝突只有 `tests/it/main.rs` 的相鄰登記行。

| 測試 | 通過 | run |
|---|---|---|
| `oh-my-moda-cli d335_` | 4 | 52736330081 |
| `oh-my-moda-cli boot2_` | 4 | 52736714335 |
| `oh-my-moda-cli d215_` | 9 | 52737157013 |
| `oh-my-moda-cli d184_` | 31（1 項略過） | 52737589495 |
| `oh-my-moda-cli sa346_` | 42 | 52738016937 |
| `oh-my-moda-agent --lib` | 1404 | 52738473181 |

驗收腳本 `SA-209-swe-ommd-edit-failure-defect.sh` 仍比對舊訊息，由 qa 更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1044 4e19f3035742082c061a624e00c122f62b899a9b（pr_merge.py）
