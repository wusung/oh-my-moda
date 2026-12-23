**Task ID:** USAGE-D-183-prompt-tool
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** PM 補充 D-183：核准工具收到的路徑欄位也是 `path`，只改 `file_path` 會被忽略。只影響 v0.9.0、v0.10.0（v0.8.0 沒有這個選項）；changelog 已寫入，公告已重送。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

「-p 權限提示由誰回答：--permission-prompts host／none 與 --permission-prompt-tool（SA-043 / REQ-043）」（約 2709），在「`allow`：以 `updatedInput` 取代原參數後執行」所在清單（約 2725）之後加：

> 已知限制：核准工具收到的 Write、Edit 路徑欄位是 `path`，不是 Claude Code 的 `file_path`。要用 `updatedInput` 改寫路徑時，必須改 `path`；只改 `file_path` 會被忽略，檔案仍寫到原路徑。預計 v0.11.0 修正（D-183）。

**Acceptance Criteria:** `rg -n 'D-183' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 列出 hooks 一節（既有）與本節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。

## Reply

**platform（2026-12-23 08:33:19）：** 已在 SA-043 一節的清單後加入 D-183 已知限制，標題未改，沒有重送公告。commit 34812cc5f。

```
$ rg -n D-183 docs/usage.md
1526:> 已知限制：hook 收到的 Write、Read 路徑欄位是 `path`，不是 Claude Code 的 `file_path`。沿用 Claude Code 的檢查腳本時，請同時讀兩個欄位，例如 `jq -r '.tool_input.file_path // .tool_input.path'`；讀不到路徑時應拒絕，不要放行。預計 v0.11.0 修正（D-183）。
2754:> 已知限制：核准工具收到的 Write、Edit 路徑欄位是 `path`，不是 Claude Code 的 `file_path`。要用 `updatedInput` 改寫路徑時，必須改 `path`；只改 `file_path` 會被忽略，檔案仍寫到原路徑。預計 v0.11.0 修正（D-183）。
```

**Done：** USAGE-D-183-prompt-tool
