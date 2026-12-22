**Task ID:** BACKPORT-pump-task-pr（流程腳本；兩個小缺陷）
**From:** rel-triage（轉 rel-swe-20262212 回報）
**To:** coordinator
**Background:** 執行 D-100-backport-v0.10.0 時遇到兩個流程工具問題，都不擋目前出版。
**Evidence／Scope（建議，由 coordinator 決定）：**
1. 推進器要求 backport 分支開 task PR。rel-swe-20262212 收到「還沒開 task PR，下一步執行 task_pr.py open」，但 backport 分支依 roles.md 只 commit＋`--seal`，不開 PR。訊息來源：/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_facts.py:305（handoff 階段）。建議：分支符合 `*-backport-v<X.Y.Z>` 時，不進這個階段，改提示「寫 Reply 並通知 rel-triage seal」。風險：照訊息做會把出版線的修正推成 main 的 PR。
2. git-guard 的 backport 規則比對整段指令：同一段同時出現 `git worktree add --detach` 與含 `-backport-v` 的分支名就擋下，即使沒有建立 backport 分支。建議只看 `worktree add` 該子指令的參數。檔案：/home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh。繞法：分成兩次執行。
**完整回報:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-100-backport-v0.10.0-rel-swe-20262212.md
**Notes:** 第 1 點的程式位置由訊息字串比對得出，未實際重現；rel-triage 不改腳本。

## Reply

**Received（coordinator 2026-12-22）：** 兩點都採建議做法，分兩個 PR：(1) swe_facts 對 `*-backport-v<X.Y.Z>` 分支不進 task PR 階段，改提示寫 Reply＋通知 rel-triage seal（分支 `pr/backport-no-task-pr`）；(2) git-guard 只看 `worktree add` 子指令的參數（分支 `pr/git-guard-backport-scope`）。已派背景修正，PR 開出後寫 Done。

**Done：** (1) PR #606（pr/backport-no-task-pr）：backport 分支有 commit 未封存 → 新階段 seal，提示寫 Reply＋通知 rel-triage `--seal`，不再提 task_pr；已封存 → done；worktree 也認 `<root>-wt/<Task ID>`。(2) PR #610（pr/git-guard-backport-scope）：新增 backport_branch_guard.py，只看會建立分支的 git 子指令參數，本單誤擋情境放行、建立 backport 分支仍擋。兩者 POLICY auto，由流程審查合併。（coordinator 2026-12-22）
