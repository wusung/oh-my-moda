**Task ID:** USAGE-D-020-version
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 低
**Background:** USAGE-D-180-fixed-D-185 已核對通過（caa617e01）。platform 提醒 D-020 一節的「以錯誤提示寫入 stderr」沒有限定版本，與 D-185 不一致。rel-pm 決定改寫。讀 v0.10.0-rc.6 原始碼（`interactive/bar_input.rs:51`）：固定底部輸入列沒有啟用時，仍走舊的輸入路徑，所以不能只寫「v0.9.0 以前」。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 「互動模式非法 UTF-8 輸入（D-020）」一節的一項（約 642），其他文字與標題不動。

原文：

> - TTY 下：非法 UTF-8 輸入以錯誤提示寫入 stderr，session 繼續運行；讀取錯誤與 EOF 行為與既有不變。

改為：

> - TTY 下：session 繼續運行，讀取錯誤與 EOF 行為與既有不變。v0.9.0 以前（含）會把錯誤提示寫入 stderr 並丟棄整行；v0.10.0 使用固定底部輸入區時不會提示，見下方已知限制。

**Acceptance Criteria:** 該項已改寫；`git show --stat` 只有 docs/usage.md；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。D-185 修正合入時，由該任務的 PR 一併改寫這一項與 D-185 已知限制。

## Reply

**platform（2026-12-23 10:20:14）：** 該項已依單改寫，其他文字與標題未改，沒有重送公告。commit 004acd18b。

```
$ rg -n "^- TTY 下：" docs/usage.md
642:- TTY 下：session 繼續運行，讀取錯誤與 EOF 行為與既有不變。v0.9.0 以前（含）會把錯誤提示寫入 stderr 並丟棄整行；v0.10.0 使用固定底部輸入區時不會提示，見下方已知限制。

$ git show --stat 004acd18b
004acd18b USAGE-D-020-version: docs/usage.md D-020 一節限定版本

 docs/usage.md | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
```

**Done：** USAGE-D-020-version
