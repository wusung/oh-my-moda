**Task ID:** SA-315
**PR:** #935 https://github.com/wusung/oh-my-moda/pull/935
**分支：** SA-315-swe-20262561
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-315-swe-20262561
**Head：** d1f12d8af01e33dff024361320aed1395ea6051a
**標題：** SA-315: MCP 工具結果的輸出上限
**開立：** task_pr.py 2026-12-29 02:16:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 行為變更
- MCP 工具的成功結果超過 50,000 字元，或估計超過 `MAX_MCP_OUTPUT_TOKENS`（預設 25,000）時，完整內容存檔，模型只收到大小、路徑與開頭 2,000 字元。含圖片的結果不受 token 上限限制。
- 工具在 `_meta` 宣告 `anthropic/maxResultSizeChars` 時，以該值取代上述上限（最多 500,000）。
- `structuredContent` 與內嵌資源計入上限；文字與 `structuredContent` 相同時只算一次。
- 錯誤結果超過 11,000 字元時只留頭尾各 5,000 字元，不存檔。
- 存檔失敗仍為成功結果，給頭尾摘錄並註明未能保存。
- 未超過上限的結果與現在相同。

## AC → 測試對照（REQ-294 AC-294-07、10、11；FR-294-09）
| AC | 測試 |
|---|---|
| AC-294-07 長結果存檔 | `ac07_long_result_is_saved` |
| AC-294-07 恰好上限不變 | `ac07_result_at_the_limit_is_unchanged` |
| AC-294-07 宣告上限 | `ac07_declared_size_raises_the_limit` |
| AC-294-07 錯誤留頭尾 | `ac07_long_error_keeps_both_ends` |
| FR-294-05 token 變數／圖片例外 | `token_variable_lowers_the_limit` |
| 圖片保留 | `image_is_kept_when_text_is_saved` |
| structuredContent 計入 | `structured_content_is_limited` |
| AC-294-10 無法存檔 | `ac10_unwritable_directory_gives_an_excerpt` |
| AC-294-11 多位元組不切字 | `ac11_multibyte_result_is_never_cut_inside_a_character` |
| FR-294-09 逐字稿與 stream-json | `transcript_and_stream_json_hold_the_replacement` |

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #935 e6755033c0cb77f4eacceccbca2dd4e622656266（pr_merge.py）
