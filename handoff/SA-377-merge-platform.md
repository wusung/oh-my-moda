**Task ID:** SA-377
**PR:** #992 https://github.com/wusung/oh-my-moda/pull/992
**分支：** SA-377-swe-20262638
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-377-swe-20262638
**Head：** d2101565ee9beef7b9a720a0dc660674aef10bf6
**標題：** 狀態列 JSON 欄位對齊 Claude Code，沒有值時省略
**開立：** task_pr.py 2026-12-30 01:22:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-377 第 1 批）

狀態列命令收到的 JSON 欄位改成與 Claude Code 相同。

- 新增 `thinking.enabled`、`fast_mode`（尚未支援，固定為 `false`）、`agent.name`。
- `workspace.added_dirs` 列出 `--add-dir` 與 `permissions.additionalDirectories` 的目錄，以前固定是空陣列。
- 以 `--resume`、`--continue` 接回有名稱的會話時，`session_name` 是原本的名稱。
- 使用說明更新在 `docs/usage.md`。

## 不相容變更

沒有值的 `session_name`、`session_id`、`transcript_path`、`agent` 整個省略，不再送 `null`；也不再送 `hook_event_name`。與 Claude Code 相同。讀取這些欄位的狀態列腳本要處理欄位不存在的情況，寫法見 `docs/usage.md`。

## 尚未包含

`prompt_id`（隨 SA-346）、`vim`（SA-097）、`effort`、`prompt_cache`、`pr`、`worktree`、`workspace.repo`、`workspace.git_worktree`（後續批次）。

## 測試（GitHub Actions，commit `d2101565e`）

- cli：`sa377_` 3、`d243_` 15、`sa096_` 5、`d124_` 16、`d195_` 10、`d256_` 30（1 ignored）、`sa210_` 26 passed
- cli `--lib statusline`：23 passed
- model `--lib thinking`：9 passed

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #992 7235e75cfd7cadf95482e181f3b1cb06a881539b（pr_merge.py）
