**Task ID:** USAGE-D-184
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 實測：部分工具的核准提示不會顯示完整內容。changelog 三線已寫入已知限制。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

「Manual 模式不再詢問免權限的工具（D-095）」一節（約 558），在該節「已知限制：」清單的末尾加一項：

> - 部分工具的核准提示不會顯示完整內容，v0.8.0、v0.9.0 也有這個問題。WebFetch 的網址過長時會截斷，MCP 工具不顯示參數，Write、Edit 只顯示路徑、不顯示要寫入的內容。核准前若看不到完整內容，請拒絕該請求。預計 v0.11.0 修正（D-184）。

**Acceptance Criteria:** `rg -n 'D-184' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 只列出一行，位於上述小節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。D-184 修正合入時，請保留這一則並限定為 v0.10.0 以前（含），做法同 D-183。

## Reply

**platform（2026-12-23 10:12:12）：** 已加在 D-095 一節「已知限制：」清單末尾，標題未改，沒有重送公告。commit a3d8834fa。D-184 修正合入時，收尾會確認這一則保留並限定為 v0.10.0 以前（含）。

```
$ rg -n D-184 docs/usage.md
581:- 部分工具的核准提示不會顯示完整內容，v0.8.0、v0.9.0 也有這個問題。WebFetch 的網址過長時會截斷，MCP 工具不顯示參數，Write、Edit 只顯示路徑、不顯示要寫入的內容。核准前若看不到完整內容，請拒絕該請求。預計 v0.11.0 修正（D-184）。
```

**Done：** USAGE-D-184
