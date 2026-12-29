**Task ID:** D-133
**PR:** #970 https://github.com/wusung/oh-my-moda/pull/970
**分支：** D-133-swe-20262603
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-133-swe-20262603
**Head：** 9c8b05a10b50c81f8ef989b3e38063d3c6d61001
**標題：** auto 模式依 Claude Code 的順序判定，明確允許與工作目錄內的編輯不送分類器
**開立：** task_pr.py 2026-12-29 16:33:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-133（REQ-289 FR-289-05、AC-289-07）
分支：D-133-swe-20262603
交接單：handoff/D-133-swe-20262603.md

`auto` 模式改依 Claude Code 的順序判定，明確允許的動作不再多花一次模型請求，也不會因分類器失敗而被擋。

**行為變更（只限 `auto` 模式）**
- 命中 allow 規則、唯讀工具、工作目錄內的編輯：直接執行，不送分類器。
- 過寬的 allow 規則（例如 `Bash`、`Bash(python3 *)`）與寫入受保護路徑（`.git`、`.claude` 等）：仍送分類器。
- 經符號連結離開工作目錄：詢問使用者；`-p` 拒絕。
- 工作目錄內的複合命令與重新導向：仍送分類器。
- 其他權限模式不變。

**主要檔案：** `permission/auto_rules.rs`（過寬規則）、`permission/auto_scope.rs`（範圍與連結）、`loop_/tool_permission.rs`。既有測試中靠工作目錄內寫入觸發分類器的，改用仍會送分類器的指令，期待值不變。

**測試（GitHub，合併 main 之後）**
- config `permission` 443（run 52474918254）
- agent `loop_` 108（run 52475263067）
- cli `d133_` 11（run 52475503074）、`sa355_` 37（run 52476001950）、`sa133_` 9（run 52476294680）
- cli `sa381_` 28（run 52477214654）、`d249_` 40（run 52477427144）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #970 12ff5477a13d9c87bcf79930ff2e7739fe3720d4（pr_merge.py）
