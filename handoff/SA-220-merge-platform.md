**Task ID:** SA-220
**PR:** #144 https://github.com/wusung/oh-my-moda/pull/144
**分支：** SA-220-swe-20261357
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-220-swe-20261357
**Head：** aa395938198a05eb474f65937917160317d614e9
**標題：** SA-220 實作 ommd session 子命令（REQ-219）
**開立：** task_pr.py 2026-12-15 04:57:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-220 session 子命令（REQ-219）task PR

**Task ID:** SA-220
**分支:** SA-220-swe-20261357
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-220-swe-20261357/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-220-swe-20261357.md

## git log --oneline main..HEAD
aa395938 SA-220: 實作 ommd session 子命令（REQ-219）

## 改了哪些檔與原因
- oh-my-moda/crates/oh-my-moda-agent/src/session.rs：SessionCommands 增加 List／RespawnOne／Create 變體（既有 Agents 重命名為 List，使 `ommd --help session` 介面契約符合 REQ-219：list, attach, logs, stop, kill, rm, respawn, respawn-one, create）；新增 SessionManager::respawn_one_session（重新生成最近的已停止／終止會話）；respawn 的 id 改為可選位置參數（未給 id 時重新生成最近會話）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/mod.rs：派發 List／RespawnOne／Create；respawn 呼叫改為僅傳 id。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/respawn.rs：移除 --all，id 改為可選位置參數；未給 id 時重新生成最近會話；找不到會話回報 "Session not found"。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/create.rs（新）：建立新背景會話並印出會話 ID。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/respawn_one.rs（新）：重新生成單個（最近的已停止／終止）背景會話。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/session/list.rs：agents.rs 僅搬移改名，無行為改動。
- oh-my-moda/crates/oh-my-moda-agent/tests/session_manager.rs（新）：會話管理員整合測試 7 筆（create/list/attach/logs/stop/remove/respawn-one/錯誤路徑）。
- oh-my-moda/crates/oh-my-moda-cli/tests/session.rs（新）：CLI 整合測試 7 筆，含 `ommd session --help` 列出全部 9 個子命令與 `session list` 空清單回傳。

## 驗收條件（REQ-219 AC-219-01～08）
- session list / attach <id|name> / logs <id|name> / stop|kill <id> / rm <id> / respawn [id] / respawn-one / create 均以 clap 子命令提供，並由 `ommd session --help` 列出。
- 會話不存在等錯誤情況回報有意義錯誤訊息（NFR-219-02）；會話管理在 DontAsk 權限模式下執行，遵守既有權限模式（NFR-219-04）。
- 驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全部通過；scripts/py/module_lint.py exit 0。

純搬移：agents.rs → list.rs 僅改檔名，無行為改動（CI 測試清單與 main 相同），不列「大量刪除」。

**已合入：** PR #144 560ee1db834e88a9d68d6f1914320bf4da6debff（pr_merge.py）
