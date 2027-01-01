**Task ID:** SA-170
**PR:** #1181 https://github.com/wusung/oh-my-moda/pull/1181
**分支：** SA-170-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775
**Head：** 8ef4559d2579093fd7158ba4d5d9262935e4799a
**標題：** 互動模式結束時印出接續會話的指令
**開立：** task_pr.py 2027-01-01 05:35:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-170
**分支:** SA-170-swe-20262775

互動模式結束時，最後印出接續會話的指令：

```
Resume this session with:
ommd --resume <會話 ID>
```

- 這次執行沒有送過訊息、使用 `--no-session-persistence`、背景會話與 `-p` 時不印。恢復會話後沒送訊息就離開，也不印。
- 由包裝程式啟動時，可用環境變數 `CLAUDE_CODE_RESUME_HINT_COMMAND` 指定顯示的指令名稱。名稱只接受英數字、`_` 與 `-`，不合格時顯示 `ommd`。設定檔的 `env` 不能設定它。
- 結束碼不變。

Commit `8ef4559d2`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `--lib`：320 項通過（run 53032241356）
- oh-my-moda-cli `sa170_`：7 項通過（run 53041642113）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
