**Task ID:** SA-354
**PR:** #979 https://github.com/wusung/oh-my-moda/pull/979
**分支：** SA-354-swe-20262616
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-354-swe-20262616
**Head：** dc0e098b2a0dbd21efc65ff69db0ba2c284086f7
**標題：** Bash 可要求在沙箱外執行
**開立：** task_pr.py 2026-12-29 21:46:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具新增 `dangerouslyDisableSandbox` 參數，讓模型為單一命令要求在沙箱外執行（REQ-073 FR-073-20）。

- `allowUnsandboxedCommands` 預設改為 `true`；設為 `false` 時忽略這個參數。使用者設定、`--settings` 或 managed 設為 `false` 時，專案設定不能改回 `true`。
- 沙箱外執行依權限模式詢問、拒絕或交給分類器；`bypassPermissions` 不詢問。必須有符合該命令的 allow 規則才能免詢問，`Bash`、`Bash(*)` 不算。
- `Bash(dangerouslyDisableSandbox:true)` 寫在 ask 或 deny 可管制這個參數，在 `bypassPermissions` 模式下也有效。
- 子代理、背景命令與 hook 改寫的參數適用相同規則；`failIfUnavailable` 不能繞過。

測試：cli 的 `sa354_` 14 項、`sa093_` 25、`sa336_` 13、`sa355_` 37、`d141_` 10、`d133_` 11，全部通過，沒有略過沙箱測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #979 845a3ad67617c0cc17d1cb42515698211a30cfaa（pr_merge.py）
