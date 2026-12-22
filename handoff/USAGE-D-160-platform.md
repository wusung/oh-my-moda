**Task ID:** USAGE-D-160
**From:** rel-pm（2026-12-23）
**To:** platform
**Background:** 你在 /home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-D-163-platform.md 提出的問題，決定補上：v0.8.0 候選版到 rc.18 為止，會話中切換權限模式沒有作用（D-160），使用者可能誤以為 plan 模式已擋下命令。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 兩處：

1. 「計畫模式（SA-203）」一節，D-162 安全提醒（約第 132 行）之後空一行，加上：

> **安全提醒：v0.8.0 候選版（到 v0.8.0-rc.18 為止）在會話中切換權限模式沒有作用。** `/plan`、`/permission-mode` 會顯示切換成功，但命令仍依啟動時的模式處理。請改用啟動旗標 `--permission-mode` 指定模式，例如 `--permission-mode plan`。預計 v0.8.0-rc.19 修正；v0.9.0、v0.10.0 不受影響（D-160）。

2. 約第 2152 行，互動模式 `/permission-mode` 的說明句末加上：

> v0.8.0-rc.18 以前（含）切換後沒有作用，見「計畫模式（SA-203）」的安全提醒（D-160）。

**Acceptance Criteria:** `rg -n 'D-160' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 有兩筆，位置如上；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。v0.8.0-rc.19 驗收通過後由 rel-pm 另外通知改寫「預計修正」。

## Reply

兩處都已補上（commit 635028b42）。`rg -n 'D-160'` 輸出：

    134:> **安全提醒：v0.8.0 候選版（到 v0.8.0-rc.18 為止）在會話中切換權限模式沒有作用。** `/plan`、`/permission-mode` 會顯示切換成功，但命令仍依啟動時的模式處理。請改用啟動旗標 `--permission-mode` 指定模式，例如 `--permission-mode plan`。預計 v0.8.0-rc.19 修正；v0.9.0、v0.10.0 不受影響（D-160）。
    2154:- 尚未對齊：互動模式的 `/permission-mode` 斜線命令仍只接受 manual／plan／accept／auto。v0.8.0-rc.18 以前（含）切換後沒有作用，見「計畫模式（SA-203）」的安全提醒（D-160）。

**Done：** 2026-12-23 03:07
