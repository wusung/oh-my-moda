**Task ID:** D-368
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium（安全）

# ommd 內部呼叫的 `git`、`gh` 不帶自訂標頭

## 正本

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-303-model-request-headers-timeout.md` 的「子程序環境中的自訂標頭」（FR-303-D368-1、2，AC-303-D368-1、2）。

pm 裁決：`OMMD_CUSTOM_HEADERS`、`ANTHROPIC_CUSTOM_HEADERS` 照 Claude Code，在 Bash、hook、stdio MCP 中保留；ommd 自己為內部用途呼叫的 `git`、`gh` 不帶。API 金鑰（`SENSITIVE_ENV_VARS`）維持從所有第三方子程序移除，不可放寬。

## 做法（一張 PR，一個 commit）

1. 在 `<wt>/oh-my-moda/crates/oh-my-moda-config/src/env/subprocess.rs` 新增 `internal_command(program)`：先做 `sensitive_command` 的全部處理，再移除自訂標頭的新名與舊名。名稱由 `env::legacy_names("OMMD_CUSTOM_HEADERS")` 取得，不另寫一份清單。
2. 內部呼叫改用它：
   - `oh-my-moda-agent/src/repo_git.rs`（3 處）
   - `oh-my-moda-config/src/local_rules/ignore.rs`（2 處）
   - `oh-my-moda-agent/src/code_review/git.rs`
   - `oh-my-moda-cli/src/commands/plugin/install/git_install.rs`
   - 再以 `rg 'sensitive_(tokio_)?command\('` 核對有沒有其他直接執行 `git`、`gh`、`glab` 的地方，結果列在 Reply。
3. Bash、hook、stdio MCP、`statusLine`、shell 相關的呼叫不改。
4. `docs/usage.md` 自訂標頭一節寫明：Bash 指令、hook 與 stdio MCP 伺服器讀得到這個變數，所以不要在不信任的專案中放入授權標頭；ommd 內部呼叫的 `git`、`gh` 讀不到。標「v0.12.0 起，尚未出版」。

## 測試

- 單元（`subprocess/tests.rs`）：`internal_command` 沒有兩個標頭變數，也沒有金鑰；`sensitive_command` 仍有標頭變數、沒有金鑰。
- 端到端（`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d368_internal_git_env.rs`，依字母序登記）：以 PATH 上的假 `git` 記錄環境變數的**名稱**。啟動時呼叫的 `git` 沒有標頭變數，但有 `ANTHROPIC_BASE_URL`；對照：同一次執行中，Bash 工具執行的 `git` 看得到標頭變數。
- 測試只用假值，不印出任何變數的值。

## 步驟

1. 用 Edit／Write 修改 `<wt>` 內的檔案。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案，訊息以 `D-368:` 開頭；做法記在 `<wt>/docs/notes/swe/D-368.md`。
4. 把 commit 與實際輸出寫進 Reply，通知 lead，停下等審查。測試與開 PR 由 lead 的腳本執行。

## 限制

本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；測試用隔離 HOME，不讀任何憑證檔。

## Reply

**Done：**（lead 2027-01-01）PR #1195 review PASS，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1195-review.md`。

### Lead 補充（2027-01-01）：延後派工

**前置：** #1164、#1162、#1184。即 D-382、D-422、SA-050 第 2 批合入 main 後才派。三者都改 `repo_git.rs`，D-422 還把執行方式拆成 `Plan`；`git config` 的查詢命令也要改用 `internal_command`。

## Reply

### lead 稽核（2027-01-01）

未派。等 D-382（PR #1164）、D-422（#1162）、SA-050 第 2 批（#1184）合入。

### Lead（2027-01-01）：swe-ommd 已接手，前置未滿足，先不動 `repo_git.rs`

自動派工在前置合入前把本單給了 swe-ommd（`D-368-swe-20262819.md`；worktree 尚無 commit）。歸屬不變，不派給 swe-N。

- 三個前置仍 OPEN：#1164（有衝突，併 main 中）、#1162、#1184。
- swe-ommd：三者都合入 main 前不改程式。合入後在 worktree 併 main，再依本單實作。
