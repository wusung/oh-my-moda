# USAGE-SA206-heading — usage.md SA-206 教學段落標錯

**From:** coordinator
**To:** pm
**Task ID:** USAGE-SA206-heading
**Date:** 2026-12-15

**Context:** v0.6.0-rc.2 公告的使用方式教學把 SA-206 指向 docs/usage.md「--vscode-insiders 旗標（對應 SA-206）」。backlog SA-206 是 `--list-models`（REQ-206-list-models.md），usage.md 另有「### --list-models」段落；`--vscode-insiders` 段落由 3de7f0e6「加入 SA-206 教學映射以利 announce.py」誤標。

**Scope / Steps:**
1. 核對 `ommd --help` 是否有 `--vscode-insiders`（本單建立時 `timeout 10 ommd --help </dev/null 2>&1 | rg -c vscode-insiders` 結果＝1），決定該段落保留（改正對應的 Task ID）或刪除。
2. 把 SA-206 的對應改到「### --list-models」段落（標題加「（SA-206）」或依 announce.py 的對應規則），讓下次公告指向正確段落。
3. commit docs/usage.md；在本檔 ## Reply 寫處置與 commit hash。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/usage.md
**Notes:** 順帶：PM 交辦的「usage.md Stop hook 連續擋 2 次 → 3 次」可在同一次更新一併處理。

## Reply

處置：commit 4ad5d5d2（docs/usage.md）。
1. `ommd --help` 有 `--vscode-insiders`（rg 回傳 1），故保留該段落，並把 `（對應 SA-206）` 改為 `（對應 SA-222）`（backlog SA-222 為 VS Code Insiders，REQ-222，已 Done）。
2. `### --list-models` 段落加上 `（對應 SA-206）`，使下次公告指向正確段落（backlog SA-206 為 `--list-models`，REQ-206-list-models.md）。
3. Stop hook 連續擋 2 次→3 次：docs/usage.md 目前無「連續擋 2 次」這段文字（搜尋無匹配），故無可改；待文件補入 Stop hook 段落時再併入修正（依 PM-2026-12-06-usage-hook-platform.md，不單獨開批次）。

**Done：** USAGE-SA206-heading 已結案。commit 4ad5d5d2 已修正 docs/usage.md：--vscode-insiders 改對應 SA-222，--list-models 加對應 SA-206；Stop hook 次數文件修正無可改（usage.md 無該段落）。