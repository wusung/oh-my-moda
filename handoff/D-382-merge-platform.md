**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** 9013652891aba55c01c5cab5a4b4299a109e47b2
**標題：** ommd 自己執行的 git 不執行 repo 設定的程式
**開立：** task_pr.py 2027-01-01 03:21:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382
**分支:** D-382-swe-20262775

ommd 自己執行的 `git`（以及 `gh`、`glab` 內部呼叫的 `git`）不再執行 repo 設定的程式，受信任的資料夾也一樣（D-382、D-385）。

- 停用 `core.fsmonitor`，以及 repo 的 hook（`.git/hooks`、`core.hooksPath`、`hook.<名稱>.command`）。先前這些程式拿得到行程中的 `GITHUB_TOKEN` 等環境變數。
- 使用者以 `GIT_CONFIG_*` 環境變數傳入的設定保留不動。
- 模型透過 Bash 執行的 `git` 不受影響，照常執行 hook。
- **行為改動：** ommd 內部建立 worktree 時不執行 `post-checkout`；大型 repo 在這些步驟沒有 fsmonitor 加速。
- 限制：設定式 hook 需要 git 2.54 以上，停用效果只驗證參數，沒有實際執行；條件式 include 在新 worktree 才生效的 hook 列不到。

## 測試

Commit `901365289`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1726 項通過（run 53019908810）
- oh-my-moda-cli `d382_`：5 項通過（run 53020524449）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
