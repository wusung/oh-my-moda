**Task ID:** D-031
**PR:** #420 https://github.com/wusung/oh-my-moda/pull/420
**分支：** D-031-swe-20261883
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-031-swe-20261883
**Head：** d1862ab7c91a97924b299efebda3ef3a3f783810
**標題：** swe-ommd 腳本依部署 ommd 支援與否傳 --task
**開立：** task_pr.py 2026-12-20 03:01:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-031：swe-ommd 腳本依部署 ommd 支援與否傳 --task

**根因：** D-030（PR #404）同一 commit 讓 `swe-ommd-start.sh`／`reload.sh`／`ensure.sh` 傳 `--task`，腳本合入 main 立即生效，但部署中 ommd 為 0.8.0-rc.2（不含 D-030），啟動即報 `error: unexpected argument '--task' found`。

**修正：** 三支腳本在 `herdr pane run` 前以 `timeout 10 ommd-moda --help </dev/null 2>&1 | head -200` 偵測 help 是否含 ` --task `；支援才附加 `--task '<Task>'`，否則只傳 `--name`。v0.9.0 部署後自動恢復傳 `--task`。不動 crates/、不動 lib-*.sh。

**驗證（實跑）：**
- `bash -n` 三支 OK；`bash_lint.py HEAD~1 HEAD` → `BASH-LINT OK 1`
- 部署中 ommd：start/reload/ensure 組出的指令皆無 `--task`（AC-1、AC-3）
- PATH 前置假 ommd-moda（help 含 `--task <TASK_ID>`）：三支皆附加 `--task`（AC-2、AC-3）
- 部署中 ommd：`--name D-017 --task D-017 --help` → `unexpected argument '--task'`；去掉 `--task` → 正常輸出 Usage

🤖 Generated with [Claude Code](https://claude.com/claude-code)
