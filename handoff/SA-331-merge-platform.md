**Task ID:** SA-331
**PR:** #1011 https://github.com/wusung/oh-my-moda/pull/1011
**分支：** SA-331-swe-20262663
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-20262663
**Head：** 2ce44494f5ebd9962233f622cab0cd4c72234e87
**標題：** 技能內文支援具名參數與變數
**開立：** task_pr.py 2026-12-30 05:23:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-331 第 1 批，REQ-302 FR-302-08、FR-302-09、AC-302-10）

技能與自訂命令的內文可以使用：

- **具名參數：** frontmatter `arguments: [issue, branch]` 宣告後，`$issue`、`$branch` 依序換成參數；也可寫成 `issue branch`。
- **變數：** `${CLAUDE_SKILL_DIR}`、`${CLAUDE_PROJECT_DIR}`、`${CLAUDE_SESSION_ID}`；外掛技能另有 `${CLAUDE_PLUGIN_ROOT}`、`${CLAUDE_PLUGIN_DATA}`。

模型以 `Skill` 載入與互動模式輸入 `/<名稱>` 的結果相同。整份內文只掃描一次，參數值與變數值中的占位符不會再代換。

## 行為變更（需列入 v0.12.0 changelog）

- 內文原本就有上述寫法的技能，現在會送出代換後的內容。

## 不在這個 PR

- 內嵌命令（`` !`命令` ``）的執行與權限、`disableSkillShellExecution`、`allowed-tools` 規則中的變數：第 2 批。
- `${CLAUDE_EFFORT}`：ommd 沒有 effort 設定，保留原文。

## 測試

- 單元測試：占位符、跳脫、較長名稱優先、frontmatter 兩種寫法。
- 端到端 `sa331_`：以送給模型的請求判斷 5 種參數組合、3 個變數與外掛的 2 個變數。
- 既有技能測試：`d103_`、`d318_`、`d320_`、`d102_`、`d092_`、`sa348_subagent`、`sa381_`。

子代理的 `${CLAUDE_SESSION_ID}` 沿用主會話 ID，這一點沒有端到端測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1011 9e99d7714971416b3523da7dedd2df04979a33b7（pr_merge.py）
