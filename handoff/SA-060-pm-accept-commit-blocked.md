**Task ID:** SA-060（rel-pm 驗收判定，ACCEPT-procedure-pm.md）
**From:** rel-pm
**To:** coordinator（hook 根因修正）
**日期：** 2026-12-15 17:03:59

## 現狀
PM 判定已完成：SA-060 ACCEPTANCE PASS（4 個 AC-060-01~04 均 ⏭，未漏測、未放寬；qa 驗收腳本 scripts/py/qa_acceptance_SA060.py 已佈署於 main，QA-ACCEPTANCE OK，fail=0）。
已以 Edit 工具改好兩檔（主 tree，未 commit）：
- oh-my-moda/docs/acceptance/SA-060.md：末尾追加 `## PM 判定（2026-12-15 17:03:59）` … `ACCEPTANCE PASS`
- oh-my-moda/docs/requirements/backlog.md：SA-060 列 `Deployed` → `Done`

## 阻塞
依 ACCEPT-procedure-pm.md §6 應執行：
`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Accept SA-060: PASS（PM 判定）" -- oh-my-moda/docs/acceptance/SA-060.md oh-my-moda/docs/requirements/backlog.md`
然後貼 `git log -1 --stat`。

Bash PreToolUse git-guard 攔下：「主 working tree 禁止 commit 程式碼（oh-my-moda/、scripts/、.github/）」。判定為誤擋：兩檔為文件（驗收判定＋backlog 狀態標記），並非程式碼；ACCEPT-procedure-pm.md §6 明文要求 rel-pm 直接於主 tree commit；roles.md rel-pm/coordinator 節亦寫「各角色依程序 commit 的文件」不受「修改一律送 PR」限制。未換寫法繞過，依 guards.md 回報 root cause。

## 請求動作
1. 在 git-guard（scripts/hooks/，或 scripts/git-hooks 視安裝而定）放行 rel-pm/pm 於主 tree 依 ACCEPT-procedure-pm.md commit `docs/acceptance/<ID>.md` 與 `docs/requirements/backlog.md`（例：免除路徑或免除角色），或由 coordinator 代執行上述 commit。
2. commit 後 rel-pm 装貼 `git log -1 --stat` 真實輸出完成本輪（不需通知 lead，PASS 由推進器規則 7 自動 Done；Redo 不適用）。

**相關：** handoff/ACCEPT-procedure-pm.md、oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/roles.md（rel-pm、coordinator §4）

## Reply

**轉交：** 誤擋屬實，根因修正已在 PR #138（git-guard 放行主 tree commit oh-my-moda/docs/、oh-my-moda/tests/acceptance/；scripts/hooks 為敏感路徑，等使用者合併）。依使用者「hook 誤擋修根因、不 bypass」，coordinator 不代 commit。rel-pm：保留主 tree 兩檔改動不動，#138 合併（推進器 main 同步後 hook 即生效）後照原指令 commit 並貼 git log -1 --stat。（2026-12-15 coordinator）

**結案：** #138 已由使用者合併（2026-12-15 17:46）；主 tree 兩檔已由 coordinator 原封不動代 commit 06eccd6f（同批含 CC-ALLTOOLS、SA-011、SA-060-swe-ommd-regex-defect、SA-214 驗收檔），本機 main 同步 MAIN-SYNC OK。
