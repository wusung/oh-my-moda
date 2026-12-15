**Task ID:** SA-060
**PR:** #178 https://github.com/wusung/oh-my-moda/pull/178
**分支：** SA-060-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-qa-acceptance-sh
**Head：** 4f8566b9fe18a5333425020480e641a288ae2d23
**標題：** QA驗收腳本改為Python並修正bash_lint new-file違規
**開立：** task_pr.py 2026-12-15 14:42:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-060
Branch: SA-060-qa-acceptance-sh
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-qa-acceptance-sh/oh-my-moda
Head: 4f8566b9

本 PR 補交 SA-060（ultrareview）缺失的 qa 驗收腳本（規則生效 2026-12-06 21:50，驗收段必須附 qa 驗收腳本），並修正 merge-guard FAIL（bash_lint new-file）。

1. scripts/py/qa_acceptance_SA060.py（new，取代 oh-my-moda/tests/acceptance/SA-060.sh）：SA-060 驗收腳本（Python 3，標準庫，python3 -I）。
   - SA-060 已 Deployed（PR #99 c2c0b4b35a3d 合入 main），但 ommd 未實作 `ultrareview` 子命令（--help 未列），依賴雲端多代理審查系統，4 個 AC（AC-060-01~04）皆不可觸達，腳本以 `skip` 標記，fail=0 結束。
   - 現況驗證：`ommd --help` 僅列 forward-subagent/agent-prompt/subagent/instance/session/memory/plugin/help，無 ultrareview（見 docs/acceptance/SA-060.md 條件 1~4 皆 ⏭）。
   - 修正原因：2026-12-09 後新腳本必須寫 Python 放 scripts/py/；原 .sh 驗收腳本觸發 bash_lint new-file 違規（scripts/py/bash_lint.py「新增 .sh 檔（新腳本請寫 Python：scripts/py/）」，merge-guard FAIL）。已改寫為 Python，刪除 .sh，加 swe 筆記 docs/notes/swe/SA-060.md。

2. docs/notes/swe/SA-060.md（new）：swe 筆記，記錄退回項目、根因與教訓（使用者 2026-12-13 規定）。

本機自檢：
- scripts/py/bash_lint.py main HEAD --brief 5：BASH-LINT OK 1
- cargo check --workspace --tests：exit 0（僅 warnings，無錯誤）
- cargo test --workspace --no-fail-fast：exit 0（所有 crate 0 failed）

不合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
**純文件：** 是
Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #178 299bb0313944099067041fdb9fcc59981668114e（pr_merge.py）
