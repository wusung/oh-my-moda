**Task ID:** SA-377
**PR:** #1032 https://github.com/wusung/oh-my-moda/pull/1032
**分支：** SA-377-swe-20262689
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-377-swe-20262689
**Head：** dba61e179f2171f35c7e814ffcbb37078ae5e472
**標題：** 狀態列 JSON 補上 git 與 worktree 欄位
**開立：** task_pr.py 2026-12-30 11:51:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-377 第 2 批）

狀態列命令收到的 JSON 補上 git 欄位，沒有值時整個省略。

- `workspace.repo.{host,owner,name}`：取自 `origin` 的網址，不含帳號與密碼。
- `workspace.git_worktree`：目前目錄屬於 linked worktree 時的名稱。
- `worktree.{name,path,original_cwd,branch,original_branch}`：以 `--worktree` 啟動或以 `EnterWorktree` 進入時才有。
- git 在背景查詢，不延遲提示框；查到後再執行一次狀態列腳本。最多 2 秒，逾時就終止 git 並省略欄位。
- 使用說明更新在 `docs/usage.md`。

剛啟動或剛切換目錄時，第一次傳入的 JSON 可能還沒有這些欄位。

## 尚未包含

`prompt_id`、`effort`、`vim`、`prompt_cache`、`pr`（後續批次）。

## 測試（GitHub Actions，commit `3b54a6613`；之後的 commit 只改 `docs/notes/swe/SA-377.md`）

- cli `--lib`：280 passed、3 ignored（這 3 項由其他測試以子行程執行，各 1 passed）
- cli `sa377_` 8、`sa096_` 5、`d243_` 19 passed

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1032 7d71a8516c19fd6c4456d6fc642ed7a86d1d85be（pr_merge.py）
