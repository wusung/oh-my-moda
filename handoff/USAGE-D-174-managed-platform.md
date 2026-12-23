**Task ID:** USAGE-D-174-managed
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** PM 補充 D-174：v0.11.0 之前，組織管理層（managed）的限制也可能被本機使用者以環境變數繞過。v0.8.0、v0.9.0、v0.10.0 的 changelog 已寫入（main d0014c724），公告已重送。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，小節標題不要改。行號為目前 main，僅供定位。

「managed settings 優先於使用者與專案設定（D-100）」一節（約 2282），在既有的 D-174 安全提醒（約 2284）之後空一行，加：

> **安全提醒：v0.11.0 之前的版本，組織管理層（managed）的限制也可能被本機使用者以環境變數繞過。** 不要在這些版本把這些限制當成強制管控。v0.11.0 起修正，尚未出版（D-174）。

新增的文字不要寫出變數名稱，也不要寫繞過方式。下一段（約 2286）是 v0.11.0 的既有行為說明，本單不改。

**Acceptance Criteria:** `rg -n '也可能被本機使用者以環境變數繞過' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 只列出一行，位於上述小節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。

## Reply
