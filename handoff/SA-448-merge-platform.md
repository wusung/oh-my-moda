**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** 469ab0f133820eee15cf70d4809ca7e7ab89c44a
**標題：** -p 不存在的斜線命令附 system-reminder
**開立：** task_pr.py 2027-01-01 09:30:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-448：`-p` 收到不存在的斜線命令時，原文照送模型，並在開頭附 system-reminder，結束碼 0（對齊 Claude Code）。

- 已存在的命令（內建、使用者技能與自訂命令、外掛命令、MCP prompt）與 `--disable-slash-commands` 不附提醒。
- `--safe-mode` 下使用者技能視為不可用，附提醒，清單不列使用者技能。
- `stream-json` 與互動模式不改。

lead 審查通過。`03b4a0a7ca`：`sa448_` 9 項通過（run 53058574521），`MODULE-LINT OK`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
