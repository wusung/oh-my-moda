**Task ID:** D-031
**PR:** #420 https://github.com/wusung/oh-my-moda/pull/420
**分支：** D-031-swe-20261883
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-031-swe-20261883
**Head：** d1862ab7c91a97924b299efebda3ef3a3f783810
**標題：** swe-ommd 腳本依部署 ommd 支援與否傳 --task
**開立：** task_pr.py 2026-12-20 03:12:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是
（只改 scripts/swe-ommd-{start,reload,ensure}.sh 三支腳本，無 crates/ 改動；merge-guard 只認此標記）

## D-031：swe-ommd 腳本依部署 ommd 支援與否傳 --task

- **Task ID：** D-031
- **分支：** D-031-swe-20261883
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-031-swe-20261883
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-031-swe-20261883.md

**git log --oneline main..HEAD：**
```
d1862ab7c D-031: swe-ommd 腳本依部署 ommd 支援與否傳 --task
```

**改了哪些檔與原因：**
- `scripts/swe-ommd-start.sh`、`scripts/swe-ommd-reload.sh`、`scripts/swe-ommd-ensure.sh`：D-030（PR #404）讓三支腳本一律傳 `--task`，但部署中 ommd 0.8.0-rc.2 不支援，啟動即報 `error: unexpected argument '--task' found`。改為啟動前以 `timeout 10 ommd-moda --help </dev/null 2>&1 | head -200` 偵測 help 是否含 ` --task `，支援才附加 `--task '<Task>'`，否則只傳 `--name`；v0.9.0 部署後自動恢復。不動 crates/、lib-*.sh。

**驗收條件與驗證（實跑）：**
- AC-1：部署中 ommd → start 組出的指令不含 `--task`（`… --name "D-017"`）。
- AC-2：PATH 前置假 ommd-moda（help 含 `--task <TASK_ID>`）→ 附加 `--task`。
- AC-3：reload／ensure 與 start 一致（兩種情境皆同）。
- 部署中 ommd：帶 `--task --help` → `unexpected argument '--task'`；不帶 → 正常 Usage。
- `bash -n` 三支 OK；`bash_lint.py HEAD~1 HEAD` → `BASH-LINT OK 1`。改動只在 scripts/，未涉及 crates/。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #420 68fb1b26124c6396ba09b0e3c22ec2f34976c66d（pr_merge.py）

## 封存（triage 代 lead，2026-12-20）
作廢理由：分支 D-031-swe-20261883 已由 PR #420 合入 main（merge 68fb1b261；commit d1862ab7c 為 main 祖先）；改動只在 scripts/（純 scripts，推進器不視為程式碼 commit，所以判為 unknown）；worktree 已回收、本地分支不存在（只剩 remotes/origin/D-031-swe-20261883，不操作遠端）；backlog D-031 為 Deployed，qa 驗收 PASS（52c8d53de）。
