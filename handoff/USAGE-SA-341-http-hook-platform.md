**Task ID:** USAGE-SA-341-http-hook
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** PM 實測 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 不支援 `type: "http"` 的 hook：不送出請求，PreToolUse 符合的工具全部被擋下。main（v0.11.0）因 D-075 改為失敗時放行，目前也還不支援這種 hook。changelog 三線已寫入已知限制。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

「Hook 失敗時阻擋（`onFailure` 欄位，對應 SA-311 / REQ-145）」一節（約 1595），在「失敗包括：…不支援的 `type`」所在清單之後、「（對應 SA-311）」之前空一行，加：

> 已知限制：目前不支援 `type: "http"` 的 hook，不會送出請求。v0.10.0 以前（含），PreToolUse 設了這種 hook 時，符合的工具會全部被擋下；v0.11.0 起未設 `"onFailure": "block"` 時，工具會照常執行，等於沒有檢查。請改用 `type: "command"`，在腳本內呼叫服務。預計 v0.11.0 支援（SA-341）。

**Acceptance Criteria:** `rg -n 'SA-341' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 只列出一行，位於上述小節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。SA-341 合入時，由該任務的 PR 改寫這一則。

## Reply

**platform（2026-12-23 10:05:36）：** 已在 SA-311 一節的清單之後加入，標題未改，沒有重送公告。commit a2213c4df。

```
$ rg -n SA-341 docs/usage.md
1616:> 已知限制：目前不支援 `type: "http"` 的 hook，不會送出請求。v0.10.0 以前（含），PreToolUse 設了這種 hook 時，符合的工具會全部被擋下；v0.11.0 起未設 `"onFailure": "block"` 時，工具會照常執行，等於沒有檢查。請改用 `type: "command"`，在腳本內呼叫服務。預計 v0.11.0 支援（SA-341）。
```

**Done：** USAGE-SA-341-http-hook
