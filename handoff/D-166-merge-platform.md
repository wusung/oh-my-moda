**Task ID:** D-166
**PR:** #984 https://github.com/wusung/oh-my-moda/pull/984
**分支：** D-166-swe-20262620
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-166-swe-20262620
**Head：** c9ac076c2dd65fcb41c95e0f5574eb668b72b4ae
**標題：** 子代理可指定模型，explorer 與 plan 不載入指示檔
**開立：** task_pr.py 2026-12-29 23:46:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-166、D-169

- Agent 工具的 `model` 參數與代理定義的 `model` 會生效；都沒有填寫時沿用啟動它的會話的模型。
- 選出的模型不在 `availableModels` 內或列在 `deniedModels` 時，改用會話的模型，並在 stderr 印一行警告。
- 內建的 `explorer`、`plan` 不載入 AGENTS.md；其他類型照常載入。
- 使用說明已更新。

測試（GitHub Actions）：cli `d166_` 7、`d169_` 4、`d084_` 11、`d313_` 7、`sa035_` 55、`subagent` 77；agent `subagent` 整合 52、單元 75，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #984 0bffdf5c1a4defea445106b37faca6403bb9ab8d（pr_merge.py）
