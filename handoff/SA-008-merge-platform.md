**Task ID:** SA-008
**PR:** #425 https://github.com/wusung/oh-my-moda/pull/425
**分支：** SA-008-swe-20261887
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-008-swe-20261887
**Head：** a82011b333f841f8a8873b581441e2978a7dd1ce
**標題：** SA-008: port AGENTS.md hierarchy from backport to main
**開立：** task_pr.py 2026-12-20 03:28:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-008：將 AGENTS.md 分層讀取移植到 main

修正 SA-008 驗收 FAIL（AC-008-01 五層 AGENTS.md 都沒注入；AC-008-03 沒有讀取失敗警告）。

### Commits
- `53455da89`：cherry-pick -x 6eb88f9c5（在 CLAUDE.md 階層後加入 project AGENTS.md 讀取）
- `30b3e7b73`：cherry-pick -x ad8a04018（5 層全改為 AGENTS.md、警告與測試同步）
- `a82011b33`：agent.rs／agent/tests.rs／claude_md.rs 中剩下的 CLAUDE.md 註解同步為 AGENTS.md（只改註解，行為不動）

cherry-pick 沒有衝突。

### 層級（claude_md.rs `hierarchy()`）
| 層 | 路徑 | qa fixture marker |
|---|---|---|
| user | `~/.claude/AGENTS.md` | XYZZY-USER-444 |
| project | `<root>/AGENTS.md` | XYZZY-PROJECT-111 |
| project | `<root>/.claude/AGENTS.md` | XYZZY-DOTDIR-222 |
| local | `<root>/AGENTS.local.md` | XYZZY-LOCAL-333 |
| local | `<root>/.claude/AGENTS.local.md` | XYZZY-DOTLOCAL-555 |

AC-008-03：如果某層存在但讀不到（例如路徑是目錄），會在 stderr 印出 `ommd: warning: cannot read AGENTS.md layer '<tag>' at <path>: <err>`（`agent.rs` 的 `load_claude_md` 以 `eprintln!` 輸出）。這行符合 qa 的 regex `warning.*cannot read`。

### 本機驗證
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：`claude_md` 8 個單元測試與 `claudemd_injection` 整合測試全部通過。唯一失敗是 `tool::todo::tests` 的 2 個測試，屬既有問題（SA-251，b07bf6883）：測試之間用 `env::set_var` 共用 process 全域的 `OMMD_SESSIONS_DIR`，平行執行時互相干擾。用 `--test-threads=1` 連跑 3 次都是 6/6 通過。本 PR 沒有碰相關檔案。
- `module_lint.py`：MODULE-LINT OK 331

### 給 lead／qa 的備註
qa 腳本 `tests/acceptance/SA-008.sh` 的 `run()` 從來沒有 `cd` 到 `$P`／`$BAD/proj`（工作目錄一直是 `$SB`）。ommd 是從 cwd 往上找 `.git` 來決定 project root，所以 project／local 層可能讀不到 fixture，需要 qa 確認腳本。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #425 751f4b3692e9014099eed046519bf41b478ddbcc（pr_merge.py）
